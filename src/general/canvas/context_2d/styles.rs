//! styles：复用原类型和状态，保留原执行顺序。
use super::*;

impl Canvas2DContext {
    pub fn set_fill_style(&mut self, paint: CanvasPaint) {
        self.state.fill = paint;
    }

    pub fn set_stroke_style(&mut self, paint: CanvasPaint) {
        self.state.stroke = paint;
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.state.global_alpha = alpha.clamp(0.0, 1.0);
    }

    pub fn set_line_width(&mut self, width: f32) {
        self.state.line_width = width.max(0.0);
    }

    pub fn set_line_cap(&mut self, cap: CanvasLineCap) {
        self.state.line_cap = cap;
    }

    pub fn set_line_join(&mut self, join: CanvasLineJoin) {
        self.state.line_join = join;
    }

    pub fn set_text_style(&mut self, size: f32, align: TextAlign, baseline: TextBaseline) {
        self.state.font_size = size.max(1.0);
        self.state.text_align = align;
        self.state.text_baseline = baseline;
    }
}
