use super::{image::Bitmap, service::bounded_text};

fn png(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut output = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(width, height, image::Rgba(color))
        .write_to(&mut output, image::ImageFormat::Png)
        .unwrap();
    output.into_inner()
}

#[test]
fn invalid_and_oversized_images_are_rejected_before_unbounded_allocation() {
    assert!(Bitmap::decode(b"not a PNG", 2048).is_err());
    assert!(Bitmap::decode(&png(257, 1, [0, 0, 0, 255]), 256).is_err());
    assert!(Bitmap::decode(&vec![0; 8 * 1024 * 1024 + 1], 2048).is_err());
}

#[test]
fn decode_uses_top_down_bgra_for_gdi() {
    let bitmap = Bitmap::decode(&png(2, 1, [10, 20, 30, 255]), 2048).unwrap();
    assert_eq!((bitmap.width, bitmap.height), (2, 1));
    assert_eq!(bitmap.bgra, [30, 20, 10, 255, 30, 20, 10, 255]);
}

#[test]
fn transparent_logo_preserves_background_and_half_alpha_blends() {
    let mut bitmap = Bitmap::decode(&png(960, 120, [40, 60, 80, 255]), 2048).unwrap();
    let invisible = Bitmap::decode(&png(1, 1, [255, 0, 0, 0]), 256).unwrap();
    bitmap.overlay_logo(&invisible);
    let offset = ((28 * 960 + 28) * 4) as usize;
    assert_eq!(&bitmap.bgra[offset..offset + 4], &[80, 60, 40, 255]);
    let half = Bitmap::decode(&png(1, 1, [240, 60, 80, 128]), 256).unwrap();
    bitmap.overlay_logo(&half);
    assert_eq!(&bitmap.bgra[offset..offset + 4], &[80, 60, 140, 255]);
}

#[test]
fn native_text_is_bounded_by_characters_without_splitting_chinese() {
    assert_eq!(bounded_text("启动\0项目", 3), "启动项");
}

#[test]
fn failure_is_visible_state_and_does_not_forge_user_cancellation() {
    use super::{StartupProgress, service::Shared};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let progress = StartupProgress(Arc::new(Shared {
        status: parking_lot::Mutex::new("启动".into()),
        cancelled: AtomicBool::new(false),
        failed: AtomicBool::new(false),
        close: AtomicBool::new(false),
        #[cfg(windows)]
        started: std::time::Instant::now(),
        #[cfg(windows)]
        hwnd: std::sync::atomic::AtomicUsize::new(0),
        #[cfg(windows)]
        paints: std::sync::atomic::AtomicUsize::new(0),
    }));
    progress.set_error("GPU 初始化失败，请关闭后查看日志");
    assert!(progress.0.failed.load(Ordering::Acquire));
    assert_eq!(
        &*progress.0.status.lock(),
        "GPU 初始化失败，请关闭后查看日志"
    );
    assert!(!progress.is_cancelled());
    progress.set_status("重试 GPU 初始化");
    assert!(!progress.0.failed.load(Ordering::Acquire));
    assert_eq!(&*progress.0.status.lock(), "重试 GPU 初始化");
}

#[cfg(windows)]
#[test]
#[ignore = "创建独立真实原生窗口，由启动验收定向执行"]
fn native_window_pumps_while_caller_is_busy_and_cancel_and_drop_close() {
    use super::{StartupSplash, StartupSplashOptions};
    use std::sync::{OnceLock, atomic::Ordering};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, IsWindow, PostMessageW, WM_CLOSE, WS_CAPTION, WS_THICKFRAME,
    };
    static IMAGE: OnceLock<Vec<u8>> = OnceLock::new();
    let options = || StartupSplashOptions {
        image: IMAGE.get_or_init(|| png(640, 360, [18, 25, 36, 255])),
        logo: None,
        title: "Xor 启动线程合同".into(),
        subtitle: "独立消息泵".into(),
        status: "初始化测试".into(),
    };
    let splash = StartupSplash::show(options()).unwrap();
    let progress = splash.progress();
    let hwnd = progress.0.hwnd.load(Ordering::Acquire) as _;
    // 安全：只读取测试自有窗口样式，保证启动图没有系统标题栏或调整边框。
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    assert_eq!(style & (WS_CAPTION | WS_THICKFRAME), 0);
    let initial = progress.0.paints.load(Ordering::Acquire);
    let busy_until = Instant::now() + Duration::from_millis(450);
    while Instant::now() < busy_until {
        std::hint::spin_loop();
    }
    assert!(progress.0.paints.load(Ordering::Acquire) >= initial + 2);
    progress.set_status("GPU 仍在忙，窗口继续响应");
    // 安全：句柄来自本测试自己的启动窗口；异步消息只请求标准关闭操作。
    assert_ne!(unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) }, 0);
    let deadline = Instant::now() + Duration::from_secs(1);
    while !progress.is_cancelled() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(progress.is_cancelled());
    splash.finish();
    // 安全：IsWindow 允许检查已经销毁的句柄，不解引用其资源。
    assert_eq!(unsafe { IsWindow(hwnd) }, 0);
    assert_eq!(progress.0.hwnd.load(Ordering::Acquire), 0);

    let splash = StartupSplash::show(options()).unwrap();
    let progress = splash.progress();
    let hwnd = progress.0.hwnd.load(Ordering::Acquire) as _;
    // 安全：所有测试消息只发送到此轮拥有的启动窗口，坐标来自实际客户端矩形。
    unsafe {
        use windows_sys::Win32::{
            Foundation::RECT,
            UI::WindowsAndMessaging::{
                GetClientRect, GetWindowRect, HTCAPTION, HTCLIENT, SendMessageW, WM_LBUTTONUP,
                WM_NCHITTEST,
            },
        };
        let mut client = RECT::default();
        let mut window = RECT::default();
        assert_ne!(GetClientRect(hwnd, &mut client), 0);
        assert_ne!(GetWindowRect(hwnd, &mut window), 0);
        let button = super::windows::chrome::close_rect(client.right);
        let x = (button.left + button.right) / 2;
        let y = (button.top + button.bottom) / 2;
        let packed = |x: i32, y: i32| ((x as u16 as usize) | ((y as u16 as usize) << 16)) as isize;
        assert_eq!(
            SendMessageW(
                hwnd,
                WM_NCHITTEST,
                0,
                packed(window.left + x, window.top + y)
            ),
            HTCLIENT as isize
        );
        assert_eq!(
            SendMessageW(
                hwnd,
                WM_NCHITTEST,
                0,
                packed(window.left + 24, window.top + 24)
            ),
            HTCAPTION as isize
        );
        PostMessageW(hwnd, WM_LBUTTONUP, 0, packed(x, y));
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    while !progress.is_cancelled() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(progress.is_cancelled());
    splash.finish();

    let splash = StartupSplash::show(options()).unwrap();
    let progress = splash.progress();
    let started = Instant::now();
    drop(splash);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(!progress.is_cancelled());
    assert_eq!(progress.0.hwnd.load(Ordering::Acquire), 0);
}
