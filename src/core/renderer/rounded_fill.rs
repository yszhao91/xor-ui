//! 原渲染器的rounded fill职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    pub fn fill_rounded_rect(
        &mut self,
        rect: Rect,
        width: f32,
        height: f32,
        radius: f32,
        color: [f32; 4],
    ) {
        // 应用变换
        let (offset_x, offset_y) = self.get_current_transform();
        let transformed_x = rect.x + offset_x;
        let transformed_y = rect.y + offset_y;
        let transformed_rect = Rect {
            x: transformed_x,
            y: transformed_y,
            width,
            height,
        };

        if self.is_rect_clipped(transformed_rect) {
            return;
        }

        if radius > 0.0 {
            self.shape_renderer.add_rounded_rect(
                transformed_x,
                transformed_y,
                width,
                height,
                radius,
                color,
            );
        } else {
            self.shape_renderer
                .add_rect(transformed_x, transformed_y, width, height, color);
        }
    }
}
