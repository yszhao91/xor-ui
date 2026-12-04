//! 无边框启动窗的关闭按钮与拖动命中；坐标随同一逻辑尺寸缩放。
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::Gdi::{
        CreatePen, DeleteObject, HDC, LineTo, MoveToEx, PS_SOLID, ScreenToClient, SelectObject,
    },
    UI::WindowsAndMessaging::{GetClientRect, HTCAPTION, HTCLIENT},
};

pub(in crate::platform::startup_splash) fn close_rect(width: i32) -> RECT {
    let scale = width as f64 / 960.0;
    RECT {
        left: width - (52.0 * scale) as i32,
        top: (12.0 * scale) as i32,
        right: width - (12.0 * scale) as i32,
        bottom: (52.0 * scale) as i32,
    }
}

fn point(lparam: LPARAM) -> POINT {
    POINT {
        x: lparam as i16 as i32,
        y: (lparam >> 16) as i16 as i32,
    }
}

pub(super) unsafe fn is_close(hwnd: HWND, lparam: LPARAM) -> bool {
    // 安全：只查询本消息所属窗口的矩形；消息已提供客户端坐标。
    unsafe {
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds);
        contains(close_rect(bounds.right), point(lparam))
    }
}

pub(super) unsafe fn hit_test(hwnd: HWND, lparam: LPARAM) -> isize {
    // 安全：WM_NCHITTEST 坐标是屏幕坐标，转换后与绘制按钮共用同一矩形。
    unsafe {
        let mut cursor = point(lparam);
        ScreenToClient(hwnd, &mut cursor);
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds);
        if contains(close_rect(bounds.right), cursor) {
            HTCLIENT as isize
        } else {
            HTCAPTION as isize
        }
    }
}

fn contains(rect: RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

pub(super) unsafe fn paint_close(dc: HDC, width: i32) {
    // 安全：画笔仅在此DC中暂用，恢复原笔后删除，不持有跨帧GDI资源。
    unsafe {
        let rect = close_rect(width);
        let inset = ((rect.right - rect.left) as f64 * 0.35) as i32;
        let pen = CreatePen(PS_SOLID, (width / 640).max(1), 0x00f0ebe4);
        if pen.is_null() {
            return;
        }
        let previous = SelectObject(dc, pen);
        MoveToEx(
            dc,
            rect.left + inset,
            rect.top + inset,
            std::ptr::null_mut(),
        );
        LineTo(dc, rect.right - inset, rect.bottom - inset);
        MoveToEx(
            dc,
            rect.right - inset,
            rect.top + inset,
            std::ptr::null_mut(),
        );
        LineTo(dc, rect.left + inset, rect.bottom - inset);
        SelectObject(dc, previous);
        DeleteObject(pen);
    }
}
