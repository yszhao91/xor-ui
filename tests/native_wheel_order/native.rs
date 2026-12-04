//! 用真实HWND消息构造重入输入；客户区坐标先独立转屏幕坐标，不反查全局光标。
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, WPARAM},
    Graphics::Gdi::ClientToScreen,
    UI::WindowsAndMessaging::{
        SendMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEWHEEL,
    },
};
use winit::{
    dpi::PhysicalPosition,
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::{Window, WindowId},
};

pub(super) struct Batch {
    hwnd: HWND,
    pub window: WindowId,
    pub points: [PhysicalPosition<f64>; 2],
    pub scale: f64,
    pub horizontal: bool,
    screen: [LPARAM; 2],
}

fn packed_point(x: i32, y: i32) -> Result<LPARAM, String> {
    let x = i16::try_from(x).map_err(|_| "屏幕X超出原WM坐标合同")?;
    let y = i16::try_from(y).map_err(|_| "屏幕Y超出原WM坐标合同")?;
    Ok((u32::from(x as u16) | (u32::from(y as u16) << 16)) as LPARAM)
}

impl Batch {
    pub fn prepare(window: &Window, horizontal: bool) -> Result<Self, String> {
        let RawWindowHandle::Win32(handle) =
            window.window_handle().map_err(|e| e.to_string())?.as_raw()
        else {
            return Err("本验收必须使用真实Win32 HWND".into());
        };
        let hwnd = handle.hwnd.get() as HWND;
        let points = [
            PhysicalPosition::new(23.0, 41.0),
            PhysicalPosition::new(201.0, 129.0),
        ];
        let mut screen = [0; 2];
        for (index, point) in points.iter().enumerate() {
            let mut physical = POINT {
                x: point.x as i32,
                y: point.y as i32,
            };
            // 安全：窗口由当前测试UI线程持有，POINT为有效独立栈值。
            if unsafe { ClientToScreen(hwnd, &mut physical) } == 0 {
                return Err("无法取得测试输入的真实屏幕坐标".into());
            }
            screen[index] = packed_point(physical.x, physical.y)?;
        }
        let scale = window.scale_factor();
        if !scale.is_finite() || scale <= 0.0 {
            return Err("原窗口DPI比例无效".into());
        }
        Ok(Self {
            hwnd,
            window: window.id(),
            points,
            scale,
            horizontal,
            screen,
        })
    }

    pub fn send_reentrant(&self) {
        let wheel = if self.horizontal {
            WM_MOUSEHWHEEL
        } else {
            WM_MOUSEWHEEL
        };
        // 两个Wheel都是+120，身份只能由原事件本身携带，不能按delta猜配对。
        // 低字：A为Ctrl+左键，B为Shift；不改系统键盘或鼠标全局状态。
        let first: WPARAM = (120 << 16) | 0x0008 | 0x0001;
        let second: WPARAM = (120 << 16) | 0x0004;
        let button_position = 23 | (41 << 16);
        // 安全：四条消息同步进入本线程持有的HWND，无外部指针或跨线程等待。
        // 调用者处于ApplicationHandler::user_event中，原runner必须缓冲后再派发。
        unsafe {
            SendMessageW(self.hwnd, WM_LBUTTONDOWN, 1, button_position);
            SendMessageW(self.hwnd, wheel, first, self.screen[0]);
            SendMessageW(self.hwnd, WM_LBUTTONUP, 0, button_position);
            SendMessageW(self.hwnd, wheel, second, self.screen[1]);
        }
    }
}
