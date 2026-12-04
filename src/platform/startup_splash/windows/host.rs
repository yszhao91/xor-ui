use super::super::{
    StartupProgress, StartupSplashError, StartupSplashOptions, image::Bitmap, service::bounded_text,
};
use super::{chrome, paint, resources::Fonts};
use std::sync::{atomic::Ordering, mpsc::SyncSender};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{InvalidateRect, UpdateWindow},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem,
            SetThreadDpiAwarenessContext,
        },
        WindowsAndMessaging::*,
    },
};

pub(super) struct Context {
    pub bitmap: Bitmap,
    pub fonts: Fonts,
    pub title: String,
    pub subtitle: String,
    pub progress: StartupProgress,
}

pub(in crate::platform::startup_splash) fn run(
    options: StartupSplashOptions,
    progress: StartupProgress,
    ready: SyncSender<Result<(), StartupSplashError>>,
) {
    if let Err(error) = run_window(options, &progress, &ready) {
        let _ = ready.send(Err(error));
    }
}

fn run_window(
    options: StartupSplashOptions,
    progress: &StartupProgress,
    ready: &SyncSender<Result<(), StartupSplashError>>,
) -> Result<(), StartupSplashError> {
    let mut bitmap = Bitmap::decode(options.image, 2048)?;
    if let Some(logo) = options.logo {
        bitmap.overlay_logo(&Bitmap::decode(logo, 256)?);
    }
    if progress.0.close.load(Ordering::Acquire) {
        return Ok(());
    }
    // 安全：线程专属 DPI 上下文；不改变 App 主线程的窗口/DPI 策略。
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let dpi_scale = GetDpiForSystem().max(96) as f64 / 96.0;
        let mut work: RECT = std::mem::zeroed();
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0) == 0 {
            return Err(platform_error("读取屏幕工作区"));
        }
        let ratio = bitmap.height as f64 / bitmap.width as f64;
        let logical_height = 960.0 * ratio + 64.0;
        let scale = dpi_scale
            .min((work.right - work.left - 64).max(320) as f64 / 960.0)
            .min((work.bottom - work.top - 64).max(240) as f64 / (logical_height + 32.0));
        let context = Box::new(Context {
            bitmap,
            fonts: Fonts::new(scale),
            title: bounded_text(&options.title, 96),
            subtitle: bounded_text(&options.subtitle, 160),
            progress: progress.clone(),
        });
        let instance = GetModuleHandleW(std::ptr::null());
        let class: Vec<u16> = format!("XorStartup-{}\0", uuid::Uuid::new_v4())
            .encode_utf16()
            .collect();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            ..std::mem::zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(platform_error("注册启动窗口"));
        }
        let style = WS_POPUP | WS_SYSMENU;
        let mut bounds = RECT {
            left: 0,
            top: 0,
            right: (960.0 * scale) as i32,
            bottom: (logical_height * scale) as i32,
        };
        AdjustWindowRectEx(&mut bounds, style, 0, WS_EX_APPWINDOW);
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        let title: Vec<u16> = format!("{}\0", context.title).encode_utf16().collect();
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            style,
            work.left + (work.right - work.left - width) / 2,
            work.top + (work.bottom - work.top - height) / 2,
            width,
            height,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            (&*context as *const Context).cast(),
        );
        if hwnd.is_null() {
            let error = platform_error("创建启动窗口");
            UnregisterClassW(class.as_ptr(), instance);
            return Err(error);
        }
        progress.0.hwnd.store(hwnd as usize, Ordering::Release);
        if SetTimer(hwnd, 1, 100, None) == 0 {
            let error = platform_error("创建启动刷新计时器");
            DestroyWindow(hwnd);
            UnregisterClassW(class.as_ptr(), instance);
            return Err(error);
        }
        if progress.0.close.load(Ordering::Acquire) {
            DestroyWindow(hwnd);
        } else {
            ShowWindow(hwnd, SW_SHOWNORMAL);
            UpdateWindow(hwnd);
            if ready.send(Ok(())).is_err() {
                progress.0.close.store(true, Ordering::Release);
            }
        }
        let mut message: MSG = std::mem::zeroed();
        loop {
            let result = GetMessageW(&mut message, std::ptr::null_mut(), 0, 0);
            if result <= 0 {
                if result < 0 {
                    eprintln!("{}", platform_error("启动消息泵"));
                }
                break;
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if IsWindow(hwnd) != 0 {
            DestroyWindow(hwnd);
        }
        progress.0.hwnd.store(0, Ordering::Release);
        UnregisterClassW(class.as_ptr(), instance);
        // Context/Fonts 在 HWND 销毁且回调不再使用其指针后自动释放。
    }
    Ok(())
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // 安全：CreateWindowExW 传入的 Box<Context> 存活至消息泵退出；只在所有者线程访问。
    unsafe {
        if message == WM_NCCREATE {
            let create = &*(lparam as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
        }
        let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Context;
        if pointer.is_null() {
            return DefWindowProcW(hwnd, message, wparam, lparam);
        }
        let context = &*pointer;
        match message {
            WM_NCHITTEST => chrome::hit_test(hwnd, lparam),
            WM_LBUTTONUP if chrome::is_close(hwnd, lparam) => {
                SendMessageW(hwnd, WM_CLOSE, 0, 0);
                0
            }
            WM_KEYDOWN if wparam == 0x1b => {
                // Escape 与自绘关闭按钮共用正常取消路径，不伪造加载成功。
                SendMessageW(hwnd, WM_CLOSE, 0, 0);
                0
            }
            WM_PAINT => {
                paint::paint(hwnd, context);
                0
            }
            WM_ERASEBKGND => 1,
            WM_TIMER => {
                if context.progress.0.close.load(Ordering::Acquire) {
                    DestroyWindow(hwnd);
                } else {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_CLOSE => {
                context.progress.0.cancelled.store(true, Ordering::Release);
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            WM_NCDESTROY => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                DefWindowProcW(hwnd, message, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

fn platform_error(operation: &str) -> StartupSplashError {
    StartupSplashError::Platform(format!("{operation}：{}", std::io::Error::last_os_error()))
}
