//! The same dialog as on X11, drawn by Blitz into a Win32 window.

use std::ptr::{null, null_mut};

use kyanite_js::DialogKind;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BeginPaint, DIB_RGB_COLORS, EndPaint, InvalidateRect, PAINTSTRUCT, SetDIBitsToDevice,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{HEIGHT, WIDTH, document, inside, pixels};
use crate::i18n::Lang;

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Closing is sent straight here; hand it to the loop below as a message.
    if message == WM_CLOSE {
        unsafe { PostMessageW(window, WM_APP, 0, 0) };
        return 0;
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

pub(super) fn run(
    kind: DialogKind,
    site: &str,
    message: &str,
    mut value: String,
    lang: Lang,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (class, title) = (wide("KyaniteDialog"), wide("Kyanite"));
    let mut document_now = document(kind, site, message, &value, lang);
    let mut image = pixels(&mut document_now);
    // SAFETY: plain Win32 calls; the strings and the pixels outlive their use.
    unsafe {
        let instance = GetModuleHandleW(null());
        let mut info: WNDCLASSW = std::mem::zeroed();
        info.lpfnWndProc = Some(procedure);
        info.hInstance = instance;
        info.lpszClassName = class.as_ptr();
        info.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&info); // Fails harmlessly from the second dialog on.
        let (width, height) = (i32::from(WIDTH), i32::from(HEIGHT));
        let mut frame = windows_sys::Win32::Foundation::RECT { left: 0, top: 0, right: width, bottom: height };
        let style = WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
        AdjustWindowRect(&mut frame, style, 0);
        let (outer_w, outer_h) = (frame.right - frame.left, frame.bottom - frame.top);
        let window = CreateWindowExW(
            WS_EX_TOPMOST, class.as_ptr(), title.as_ptr(), style,
            (GetSystemMetrics(SM_CXSCREEN) - outer_w) / 2, (GetSystemMetrics(SM_CYSCREEN) - outer_h) / 2,
            outer_w, outer_h, null_mut(), null_mut(), instance, null(),
        );
        if window.is_null() {
            return Err("CreateWindowExW failed".into());
        }
        SetForegroundWindow(window);
        let mut event: MSG = std::mem::zeroed();
        // Only this window's messages, so the browser is not re-entered.
        let answer = loop {
            if GetMessageW(&mut event, window, 0, 0) <= 0 {
                break None;
            }
            match event.message {
                WM_PAINT => {
                    let mut paint: PAINTSTRUCT = std::mem::zeroed();
                    let context = BeginPaint(window, &mut paint);
                    let mut bitmap: BITMAPINFO = std::mem::zeroed();
                    bitmap.bmiHeader.biSize = size_of_val(&bitmap.bmiHeader) as u32;
                    bitmap.bmiHeader.biWidth = width;
                    bitmap.bmiHeader.biHeight = -height; // Top row first.
                    bitmap.bmiHeader.biPlanes = 1;
                    bitmap.bmiHeader.biBitCount = 32;
                    bitmap.bmiHeader.biCompression = BI_RGB;
                    SetDIBitsToDevice(
                        context, 0, 0, width as u32, height as u32, 0, 0, 0, height as u32,
                        image.as_ptr().cast(), &bitmap, DIB_RGB_COLORS,
                    );
                    EndPaint(window, &paint);
                }
                WM_APP => break None,
                WM_LBUTTONDOWN => {
                    let x = f64::from(event.lParam as u16 as i16);
                    let y = f64::from((event.lParam >> 16) as u16 as i16);
                    if inside(&document_now, "#ok", x, y) {
                        break Some(value);
                    }
                    if inside(&document_now, "#cancel", x, y) {
                        break None;
                    }
                }
                WM_CHAR => {
                    let changed = match event.wParam as u32 {
                        13 => break Some(value),
                        27 => break None,
                        8 if kind == DialogKind::Prompt => value.pop().is_some(),
                        code if code >= 32 && kind == DialogKind::Prompt => {
                            char::from_u32(code).map(|c| value.push(c)).is_some()
                        }
                        _ => false,
                    };
                    if changed {
                        document_now = document(kind, site, message, &value, lang);
                        image = pixels(&mut document_now);
                        InvalidateRect(window, null(), 0);
                    }
                }
                _ => {
                    TranslateMessage(&event);
                    DispatchMessageW(&event);
                }
            }
        };
        DestroyWindow(window);
        Ok(answer)
    }
}
