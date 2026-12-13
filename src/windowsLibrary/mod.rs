use std::ffi::c_void;
use windows::{
    core::{w, Result},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            GetDC, ReleaseDC, StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
            SRCCOPY,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, PeekMessageW,
            PostQuitMessage, RegisterClassW, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
            CW_USEDEFAULT, MSG, PM_REMOVE, WM_DESTROY, WM_QUIT, WNDCLASSW, WS_OVERLAPPEDWINDOW,
            WS_VISIBLE,
        },
    },
};

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    crate::coreSystems::systems::inputScripts::input::process_window_message(message, wparam, lparam);

    unsafe {
        match message {
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

/// Creates a native Windows window and returns its `HWND`.
pub fn create_window(title: &str, width: u16, height: u16) -> Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class_name = w!("RustNativeWindow");

        let window_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: class_name,
            ..WNDCLASSW::default()
        };

        if RegisterClassW(&window_class) == 0 {
            return Err(windows::core::Error::from_win32());
        }

        let title = windows::core::HSTRING::from(title);
        let title = title.as_wide().to_vec();

        let hwnd = CreateWindowExW(
            Default::default(),
            class_name,
            windows::core::PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            i32::from(width),
            i32::from(height),
            None,
            None,
            instance,
            None,
        )?;

        if hwnd.is_invalid() {
            return Err(windows::core::Error::from_win32());
        }

        Ok(hwnd)
    }
}

/// Drains pending window messages. Returns `false` when the window receives `WM_QUIT`.
pub fn poll_events() -> bool {
    crate::coreSystems::systems::inputScripts::input::begin_frame();
    unsafe {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            if message.message == WM_QUIT {
                return false;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        true
    }
}

/// Blits a `0x00RRGGBB` pixel buffer of size `width * height` onto `hwnd`.
pub fn draw_pixels(hwnd: HWND, width: u16, height: u16, pixels: &[u32]) {
    if width == 0 || height == 0 {
        return;
    }
    let expected_len = usize::from(width).saturating_mul(usize::from(height));
    if pixels.len() < expected_len {
        return;
    }

    let width_i32 = i32::from(width);
    let height_i32 = i32::from(height);

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width_i32,
            biHeight: -height_i32, // negative for top-down pixel buffer
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    unsafe {
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let dest_w = (rect.right - rect.left).max(1);
        let dest_h = (rect.bottom - rect.top).max(1);

        let hdc = GetDC(hwnd);
        if !hdc.is_invalid() {
            StretchDIBits(
                hdc,
                0,
                0,
                dest_w,
                dest_h,
                0,
                0,
                width_i32,
                height_i32,
                Some(pixels.as_ptr() as *const c_void),
                &bmi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(hwnd, hdc);
        }
    }
}
