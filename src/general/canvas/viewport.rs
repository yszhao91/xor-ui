//! 通用 Canvas 的逻辑布局到物理视口映射，不依赖渲染引擎或产品相机。

use super::CanvasViewport;

impl CanvasViewport {
    /// 返回物理像素中的 `[x, y, width, height]`。
    ///
    /// 原点采用与两种应用桥接一致的舍入方式；宽高使用 Canvas 已计算的
    /// 像素尺寸，不能由各 App 再次换算或采用不同的 DPI 规则。
    pub fn physical_bounds(&self) -> [u32; 4] {
        let scale = self.scale_factor.max(0.1);
        [
            (self.world_rect.x * scale).round().max(0.0) as u32,
            (self.world_rect.y * scale).round().max(0.0) as u32,
            self.pixel_width,
            self.pixel_height,
        ]
    }
}
