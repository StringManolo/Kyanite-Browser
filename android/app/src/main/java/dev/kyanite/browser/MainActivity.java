package dev.kyanite.browser;

import android.app.Dialog;
import android.app.NativeActivity;
import android.content.ContentValues;
import android.content.Context;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Bundle;
import android.provider.MediaStore;
import android.system.ErrnoException;
import android.system.Os;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.widget.ImageView;

import java.io.File;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.function.IntConsumer;

/** What NativeActivity cannot do: the on-screen keyboard, dialogs and shared files. */
public class MainActivity extends NativeActivity {
    static {
        // The native threads get 2 MiB by default, no more than scripts alone may use.
        try {
            Os.setenv("RUST_MIN_STACK", "16777216", true);
        } catch (ErrnoException error) {
            android.util.Log.w("Kyanite", "cannot raise the stack size", error);
        }
        System.loadLibrary("kyanite_android");
    }

    /** A typed code point; 8 is backspace and 13 is Enter. */
    static native void key(int code);

    private static final int CANCEL = 0, TAP = 1, KEY = 2;
    private final LinkedBlockingQueue<int[]> events = new LinkedBlockingQueue<>();
    private View input;
    private Dialog dialog;
    private Bitmap bitmap;
    private ImageView image;

    /** A view the keyboard can type into; every character goes to {@code sink}. */
    private static class Typing extends ImageView {
        private final IntConsumer sink;

        Typing(Context context, IntConsumer sink) {
            super(context);
            this.sink = sink;
            setFocusable(true);
            setFocusableInTouchMode(true);
        }

        @Override public boolean onCheckIsTextEditor() { return true; }

        @Override public InputConnection onCreateInputConnection(EditorInfo info) {
            // "Visible password" makes keyboards send characters at once, without composing.
            info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD;
            info.imeOptions = EditorInfo.IME_ACTION_GO | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
            return new BaseInputConnection(this, false) {
                @Override public boolean commitText(CharSequence text, int position) {
                    text.codePoints().forEach(c -> sink.accept(c == '\n' ? 13 : c));
                    return true;
                }
                @Override public boolean deleteSurroundingText(int before, int after) {
                    for (int i = 0; i < before; i++) sink.accept(8);
                    return true;
                }
                @Override public boolean performEditorAction(int action) {
                    sink.accept(13);
                    return true;
                }
                @Override public boolean sendKeyEvent(KeyEvent event) {
                    if (event.getAction() != KeyEvent.ACTION_DOWN) return true;
                    int code = event.getKeyCode() == KeyEvent.KEYCODE_DEL ? 8
                        : event.getKeyCode() == KeyEvent.KEYCODE_ENTER ? 13 : event.getUnicodeChar();
                    if (code != 0) sink.accept(code);
                    return true;
                }
            };
        }
    }

    @Override protected void onCreate(Bundle saved) {
        // Before the native side starts a new log: keep the last run's, crashes included.
        export();
        start(getIntent());
        super.onCreate(saved);
        input = new Typing(this, MainActivity::key);
        addContentView(input, new android.view.ViewGroup.LayoutParams(1, 1));
    }

    /** An address to open and, in debug builds, the timing log of the benchmarks. */
    private void start(android.content.Intent intent) {
        try {
            String url = intent.getStringExtra("url");
            if (url != null) Os.setenv("KYANITE_START", url, true);
            boolean debuggable = (getApplicationInfo().flags
                & android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE) != 0;
            if (debuggable && intent.getBooleanExtra("perf", false)) {
                Os.setenv("KYANITE_PERF", new File(getFilesDir(), "perf.jsonl").getPath(), true);
                if (intent.getBooleanExtra("perfdom", false)) Os.setenv("KYANITE_PERF_DOM", "1", true);
            }
        } catch (ErrnoException error) {
            android.util.Log.w("Kyanite", "cannot read the start options", error);
        }
    }

    @Override protected void onPause() {
        // The native thread may be waiting for a dialog; release it first.
        if (dialog != null) events.add(new int[] {CANCEL, 0, 0});
        export();
        super.onPause();
    }

    /** Called from native code: the status bar's height, in CSS pixels. */
    public int topInset() {
        int id = getResources().getIdentifier("status_bar_height", "dimen", "android");
        if (id == 0) return 24;
        return (int) Math.ceil(getResources().getDimensionPixelSize(id)
            / getResources().getDisplayMetrics().density);
    }

    /** Called from native code; null when the clipboard holds no text. */
    public String clipboard() {
        android.content.ClipData clip = getSystemService(android.content.ClipboardManager.class).getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) return null;
        CharSequence text = clip.getItemAt(0).coerceToText(this);
        return text == null ? null : text.toString();
    }

    /** Called from native code. */
    public void setClipboard(String text) {
        getSystemService(android.content.ClipboardManager.class)
            .setPrimaryClip(android.content.ClipData.newPlainText("Kyanite", text));
    }

    /** Called from native code. */
    public void keyboard(boolean show) {
        runOnUiThread(() -> {
            InputMethodManager manager = getSystemService(InputMethodManager.class);
            if (show) {
                input.requestFocus();
                manager.showSoftInput(input, 0);
            } else {
                manager.hideSoftInputFromWindow(input.getWindowToken(), 0);
            }
        });
    }

    /** Called from native code: shows or repaints the dialog. */
    public void dialog(int[] pixels, int width, int height, boolean typing) {
        runOnUiThread(() -> {
            bitmap = Bitmap.createBitmap(pixels, width, height, Bitmap.Config.ARGB_8888);
            if (dialog != null) {
                image.setImageBitmap(bitmap);
                return;
            }
            events.clear();
            image = new Typing(this, c -> events.add(new int[] {KEY, c, 0}));
            image.setImageBitmap(bitmap);
            image.setScaleType(ImageView.ScaleType.FIT_XY);
            image.setOnTouchListener((view, event) -> {
                if (event.getAction() == android.view.MotionEvent.ACTION_UP) {
                    events.add(new int[] {TAP,
                        (int) (event.getX() * width / view.getWidth()),
                        (int) (event.getY() * height / view.getHeight())});
                }
                return true;
            });
            dialog = new Dialog(this);
            dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
            float scale = Math.min(getResources().getDisplayMetrics().density,
                getResources().getDisplayMetrics().widthPixels * 0.95f / width);
            dialog.setContentView(image, new android.view.ViewGroup.LayoutParams(
                (int) (width * scale), (int) (height * scale)));
            dialog.setCanceledOnTouchOutside(false);
            dialog.setOnCancelListener(d -> events.add(new int[] {CANCEL, 0, 0}));
            dialog.show();
            if (typing) {
                image.requestFocus();
                image.postDelayed(() -> getSystemService(InputMethodManager.class).showSoftInput(image, 0), 200);
            }
        });
    }

    /** Called from native code; blocks until the person does something. */
    public int[] dialogEvent() throws InterruptedException {
        return events.take();
    }

    /** Called from native code. */
    public void closeDialog() {
        runOnUiThread(() -> {
            if (dialog != null) dialog.dismiss();
            dialog = null;
        });
    }

    /** Copies the log and the downloads to Download/Kyanite, where any app can read them. */
    private void export() {
        copy(new File(getFilesDir(), ".kyanite-browser.log"), "kyanite-browser.log.txt");
        File[] downloads = new File(getFilesDir(), "Downloads").listFiles();
        if (downloads != null) {
            for (File file : downloads) copy(file, file.getName());
        }
    }

    private void copy(File from, String name) {
        if (!from.isFile()) return;
        try {
            Uri collection = MediaStore.Downloads.EXTERNAL_CONTENT_URI;
            getContentResolver().delete(collection, MediaStore.MediaColumns.DISPLAY_NAME + "=?", new String[] {name});
            ContentValues values = new ContentValues();
            values.put(MediaStore.MediaColumns.DISPLAY_NAME, name);
            values.put(MediaStore.MediaColumns.RELATIVE_PATH, "Download/Kyanite");
            Uri to = getContentResolver().insert(collection, values);
            try (InputStream in = Files.newInputStream(from.toPath());
                    OutputStream out = getContentResolver().openOutputStream(to)) {
                byte[] buffer = new byte[65536];
                for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
            }
        } catch (Exception error) {
            android.util.Log.w("Kyanite", "cannot export " + name, error);
        }
    }
}
