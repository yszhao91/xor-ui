use super::host::Context;
use std::sync::atomic::Ordering;
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
};

pub(super) unsafe fn paint(hwnd: HWND, context: &Context) {
    // 安全：本函数仅在窗口所属消息线程 WM_PAINT 中调用；DC 在此范围成对释放。
    unsafe {
        let mut paint: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut paint);
        if dc.is_null() {
            return;
        }
        let mut rect: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rect);
        let width = rect.right.max(1);
        let height = rect.bottom.max(1);
        let scale = width as f64 / 960.0;
        let footer = (64.0 * scale).round().max(1.0) as i32;
        let image_height = height - footer;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: context.bitmap.width,
                biHeight: -context.bitmap.height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            },
            ..std::mem::zeroed()
        };
        SetStretchBltMode(dc, HALFTONE);
        StretchDIBits(
            dc,
            0,
            0,
            width,
            image_height,
            0,
            0,
            context.bitmap.width,
            context.bitmap.height,
            context.bitmap.bgra.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        super::chrome::paint_close(dc, width);
        fill(
            dc,
            RECT {
                left: 0,
                top: image_height,
                right: width,
                bottom: height,
            },
            0x001b1713,
        );
        let old_mode = SetBkMode(dc, TRANSPARENT as i32);
        let old_color = SetTextColor(dc, 0x00f7f2e9);
        let old_font = SelectObject(dc, context.fonts.title);
        text(
            dc,
            &context.title,
            scaled_rect(110, 29, 780, 72, scale),
            DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        SelectObject(dc, context.fonts.body);
        SetTextColor(dc, 0x00d0c4b4);
        text(
            dc,
            &context.subtitle,
            scaled_rect(112, 77, 780, 105, scale),
            DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let status = context.progress.0.status.lock().clone();
        let failed = context.progress.0.failed.load(Ordering::Acquire);
        SetTextColor(dc, if failed { 0x009cafff } else { 0x00f0ebe4 });
        let left = (28.0 * scale) as i32;
        text(
            dc,
            &status,
            RECT {
                left,
                top: image_height + (13.0 * scale) as i32,
                right: width - (150.0 * scale) as i32,
                bottom: height - (16.0 * scale) as i32,
            },
            DT_SINGLELINE | DT_END_ELLIPSIS | DT_VCENTER,
        );
        let elapsed = context.progress.0.started.elapsed().as_secs_f64();
        SetTextColor(dc, 0x00d0c4b4);
        text(
            dc,
            &format!("{elapsed:.1} s"),
            RECT {
                left: width - (140.0 * scale) as i32,
                top: image_height,
                right: width - left,
                bottom: height,
            },
            DT_SINGLELINE | DT_RIGHT | DT_VCENTER,
        );
        // 循环光标仅表示工作仍在进行，不对应虚构的完成百分比。
        let track = width - 2 * left;
        let segment = (80.0 * scale) as i32;
        let offset = ((elapsed * 130.0 * scale) as i32) % (track + segment) - segment;
        fill(
            dc,
            RECT {
                left,
                top: height - (9.0 * scale) as i32,
                right: width - left,
                bottom: height - (7.0 * scale) as i32,
            },
            0x003c342d,
        );
        if !failed {
            fill(
                dc,
                RECT {
                    left: (left + offset).max(left),
                    top: height - (9.0 * scale) as i32,
                    right: (left + offset + segment).min(width - left),
                    bottom: height - (7.0 * scale) as i32,
                },
                0x00d6a34a,
            );
        }
        SelectObject(dc, old_font);
        SetTextColor(dc, old_color);
        SetBkMode(dc, old_mode);
        EndPaint(hwnd, &paint);
        context.progress.0.paints.fetch_add(1, Ordering::Release);
    }
}

unsafe fn fill(dc: HDC, rect: RECT, color: u32) {
    // 安全：创建的临时刷子在 FillRect 返回后删除，不被选入 DC。
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, &rect, brush);
        DeleteObject(brush);
    }
}

unsafe fn text(dc: HDC, text: &str, mut rect: RECT, flags: u32) {
    let mut utf16: Vec<u16> = text.encode_utf16().collect();
    // 安全：UTF-16 缓冲在 DrawTextW 同步调用内有效，长度显式传递且无修改标志。
    unsafe {
        DrawTextW(dc, utf16.as_mut_ptr(), utf16.len() as i32, &mut rect, flags);
    }
}

fn scaled_rect(left: i32, top: i32, right: i32, bottom: i32, scale: f64) -> RECT {
    RECT {
        left: (left as f64 * scale) as i32,
        top: (top as f64 * scale) as i32,
        right: (right as f64 * scale) as i32,
        bottom: (bottom as f64 * scale) as i32,
    }
}
