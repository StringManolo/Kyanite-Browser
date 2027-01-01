# Kyanite Browser (prototype)

| Folder | What it is |
|---|---|
| `crates/core` | Headless core: addresses, network, downloads and tabs |
| `crates/desktop` | X11 window, rendered on the CPU only (Blitz) |
| `crates/js` | QuickJS (`rquickjs`) bound to the Blitz DOM |
| `packaging` | Icon and desktop entry |

    cargo run --release -p kyanite-browser -- example.com

## Usage

Address bar, tabs, back, forward, reload and scrollbars.
Type an address or a search in the bar; searches go to DuckDuckGo by default.

Shortcuts: Ctrl+T, Ctrl+Shift+N (private tab), Ctrl+W, Ctrl+R or F5, Ctrl+H
(history), Ctrl+J (downloads), Alt+Left, Alt+Right.

## Settings

The ☰ button opens `kyanite://settings`: language (English, Spanish), theme,
font size, search engines, history, downloads, cookies and per-site blocking,
saved passwords and developer mode (turn JavaScript, resources or single
browser features off, change the user agent, use a proxy). `about:config`
lists every setting. Extensions are only a placeholder for now.

Everything is kept in `~/.kyanite-browser/`. Saved passwords are encrypted with
AES-256-GCM. By default the key is in `passwords.key` (readable only by your
user), so anyone who can read your files can read both. Set a master password on
the Passwords page to keep the key out of the disk; it cannot be recovered if you
forget it. Site data (`localStorage`, `indexedDB`) is in `storage/`, one file per
site, **not** encrypted. Private tabs keep cookies and site data in memory and
leave no history, but downloaded files stay on disk.

## Runtime dependencies (Kyanite / Debian)

    kpkg add libxkbcommon-x11-0 libxkbcommon0 libx11-6 libx11-xcb1 libxcb1 libxcb-xkb1 libxext6 libxfixes3 libxi6 libxcursor1 libfontconfig1 fonts-dejavu-core ca-certificates

For Chinese, Japanese, Korean, flags and emoji (the CJK package is large):

    kpkg add fonts-noto-cjk fonts-noto-color-emoji

## Menu entry and icon

The window icon is built into the binary. To add the browser to the application menu:

    mkdir -p ~/.local/share/applications ~/.local/share/icons/hicolor/256x256/apps
    cp packaging/kyanite-browser.desktop ~/.local/share/applications/
    cp packaging/kyanite-browser.png ~/.local/share/icons/hicolor/256x256/apps/

The desktop entry expects `kyanite-browser` to be in your `PATH`.

## Downloads

Anything that is not a page is saved to `~/Downloads` (or `XDG_DOWNLOAD_DIR`) without overwriting.

## Video and sound

`<video>` and `<audio>` play H.264 and AAC in MP4, as files or streamed through
Media Source. Pages are told that nothing above 640x480 or 30 fps plays, so
that streaming sites pick what a phone can decode in software.
Sound needs a PulseAudio server and `libpulse-simple.so.0`; without them the
picture plays in silence.

The build compiles a small FFmpeg (LGPL v2.1, `packaging/build-ffmpeg.sh`) into
the browser. It needs `git`, `make`, `nasm` (x86) and a C compiler.

## Debugging a site

`KYANITE_DUMP=1` keeps a copy of everything a page is made of in
`~/.kyanite-browser-dump/`. `KYANITE_REPLAY=<one of its folders>` then answers
every request from that copy, without network; the log lists what is missing.
Dumps may hold private data.

## JavaScript

Classic scripts and ES modules (with import maps), scripts added at run time, a DOM
large enough for React 18, custom elements, events, timers, `URL`, `fetch`,
`XMLHttpRequest` and history. Also:

- Web Crypto: SHA, HMAC, AES-GCM (12 or 16 byte IV), PBKDF2, HKDF, ECDH and ECDSA on P-256
- `localStorage`, `sessionStorage` and `indexedDB`, kept per site
- Web Workers, WebAssembly, WebSocket and WebRTC data channels
- dialogs, forms and drop-down lists (lists need JavaScript on the page)

`fetch` and `XMLHttpRequest` reach other origins only when they allow it, without
cookies. `document.cookie` uses the same cookie jar as the network. Bodies are
bytes both ways (`arrayBuffer`, `Blob`, `FormData` uploads).

## Security

- Cookies: `HttpOnly`, `Secure`, `SameSite` (`Lax` when a cookie says nothing)
  and the public suffix list.
- HSTS is remembered (in `hsts.json`), and https pages do not load plain http.
  There is no preload list, so the first visit typed as `http://` is not covered.
- `Content-Security-Policy`: scripts, inline handlers, `eval`, connections,
  workers, forms and downloaded styles, images and fonts. Inline styles are not
  restricted, and code inside workers is not either. Developer mode can switch it off.

There is no sandbox: a bug in the browser runs with your user's rights.

`Intl` covers English and Spanish only. Frames are not loaded (an empty one has a
blank document) and a 2D canvas accepts drawing calls but paints nothing.

WebRTC carries data channels only: no audio or video, and no TURN relay, so two
devices behind strict NATs (some mobile networks) cannot reach each other. WebRTC
talks directly over UDP and shows sites your network address; with a proxy set it
is switched off.

Missing: WebGL, video, shadow DOM, service workers, CORS
preflight, file pickers, RSA and AES-CBC. Sites such as
YouTube will not work.
Script errors are written to the log with the code around the failing spot.

## If it closes or a page looks blank

The log is in `~/.kyanite-browser.log`. A small parent process writes it, so it
also says how the browser ended (signal or exit code) and, after an abort, where. To narrow the problem down, try one at a time:

    KYANITE_NO_JS=1 kyanite-browser github.com
    KYANITE_NO_RESOURCES=1 kyanite-browser github.com
    STYLO_THREADS=1 kyanite-browser github.com

To report a page that fails, keep a copy of what the browser received (HTML,
CSS, scripts, answers to `fetch`, and the document after the scripts):

    KYANITE_DUMP=1 kyanite-browser example.com

Each run gets a folder in `~/.kyanite-browser-dump/`, with the addresses in
`index.txt`. Private tabs are never dumped. The files may hold personal data:
look before sharing them, and delete them afterwards.

Native backtrace: `kpkg add gdb`, then
`gdb -batch -ex run -ex bt --args kyanite-browser github.com`

## Performance and errors

[The latest report](https://github.com/stringmanolo/kyanite-browser/blob/performance-report/REPORT.md)
compares load times with Chromium and Firefox, breaks down where the time goes and lists each site's errors.
CI writes it after every push to `master` and every tag; the file appears after the first run.
The benchmark is in [`bench/`](bench/). To time one run by hand: `KYANITE_PERF=perf.jsonl kyanite-browser <url>`.

The Android APK of a release is signed if the repository has the secrets `ANDROID_KEYSTORE_BASE64`,
`ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`; otherwise it is a debug build.

## Pending

Bookmarks, Android and terminal.
