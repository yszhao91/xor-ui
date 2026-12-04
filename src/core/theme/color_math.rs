//! color_math：复用原类型和状态，保留原执行顺序。
use super::*;

impl ColorPalette {
    /// 创建紧凑主题
    pub fn compact() -> Self {
        // 紧凑主题可以调整间距和字体大小
        Self::light()
    }
}

impl ColorPalette {
    /// 颜色插值
    pub fn lerp(&self, a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]
    }

    /// 获取颜色并加亮
    pub fn lighten(&self, color: [f32; 4], amount: f32) -> [f32; 4] {
        let r = (color[0] + amount).min(1.0);
        let g = (color[1] + amount).min(1.0);
        let b = (color[2] + amount).min(1.0);
        [r, g, b, color[3]]
    }

    /// 获取颜色并变暗
    pub fn darken(&self, color: [f32; 4], amount: f32) -> [f32; 4] {
        let r = (color[0] - amount).max(0.0);
        let g = (color[1] - amount).max(0.0);
        let b = (color[2] - amount).max(0.0);
        [r, g, b, color[3]]
    }
}
