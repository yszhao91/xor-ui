use windows_sys::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, HFONT};

pub(super) struct Fonts {
    pub title: HFONT,
    pub body: HFONT,
}

impl Fonts {
    pub fn new(scale: f64) -> Self {
        let face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
        // 安全：字体名指针有效至调用结束，返回的 GDI 对象仅由消息线程拥有。
        unsafe {
            Self {
                title: CreateFontW(
                    -(32.0 * scale) as i32,
                    0,
                    0,
                    0,
                    600,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    face.as_ptr(),
                ),
                body: CreateFontW(
                    -(14.0 * scale) as i32,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    face.as_ptr(),
                ),
            }
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        // 安全：所有 DC 已恢复旧字体，只有本线程持有这两个字体的所有权。
        unsafe {
            if !self.title.is_null() {
                DeleteObject(self.title);
            }
            if !self.body.is_null() {
                DeleteObject(self.body);
            }
        }
    }
}
