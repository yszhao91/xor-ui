//! 原渲染器的drawing职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    pub fn occlude_text_rect(&mut self, local_rect: Rect) {
        let (offset_x, offset_y) = self.get_current_transform();
        let world_rect = Rect::new(
            local_rect.x + offset_x,
            local_rect.y + offset_y,
            local_rect.width,
            local_rect.height,
        );
        self.text_renderer.data.occlude_rect(world_rect);
        self.text_occlusion_rects.push(world_rect);
    }

    pub(super) fn is_text_occluded(&self, world_rect: Rect) -> bool {
        self.text_occlusion_rects
            .iter()
            .any(|occlusion| rects_overlap(*occlusion, world_rect))
    }

    pub fn draw_line(&mut self, start: Point, end: Point, width: f32, color: [f32; 4]) {
        let (offset_x, offset_y) = self.get_current_transform();
        let start_x = start.x + offset_x;
        let start_y = start.y + offset_y;
        let end_x = end.x + offset_x;
        let end_y = end.y + offset_y;
        let half_width = width / 2.0;
        let bounds = Rect::new(
            start_x.min(end_x) - half_width,
            start_y.min(end_y) - half_width,
            (start_x - end_x).abs() + width,
            (start_y - end_y).abs() + width,
        );

        if self.is_rect_clipped(bounds) {
            return;
        }

        self.shape_renderer
            .add_line(start_x, start_y, end_x, end_y, width, color);
    }

    /// 绘制已经三角剖分的彩色二维网格。
    ///
    /// 顶点使用当前组件的局部坐标；渲染上下文负责叠加组件位移并执行
    /// 当前矩形裁剪。调用者仍需保证索引合法且三角形绕序一致。
    pub fn fill_colored_mesh(&mut self, vertices: &[(Point, [f32; 4])], indices: &[u32]) {
        if vertices.len() < 3 || indices.len() < 3 {
            return;
        }

        let (offset_x, offset_y) = self.get_current_transform();
        let transformed = vertices
            .iter()
            .map(|(point, color)| (Point::new(point.x + offset_x, point.y + offset_y), *color))
            .collect::<Vec<_>>();
        let bounds = points_bounds(transformed.iter().map(|(point, _)| *point));
        if bounds.is_none_or(|bounds| self.is_rect_clipped(bounds)) {
            return;
        }

        self.shape_renderer.add_colored_mesh(&transformed, indices);
    }

    pub fn measure_text(&self, text: &str, font_size: f32) -> f32 {
        if let Some(fonts) = &self.text_renderer.font_system {
            return fonts.shape_text(text, font_size).width;
        }
        text.chars()
            .map(|character| fallback_text_advance(character, font_size))
            .sum()
    }
}
