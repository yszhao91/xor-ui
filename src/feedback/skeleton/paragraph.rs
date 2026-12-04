//! 原所有者的paragraph职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone)]
pub struct SkeletonParagraph {
    pub rows: usize,
    pub width: Vec<String>,
    pub active: bool,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for SkeletonParagraph {
    fn default() -> Self {
        Self::new(3)
    }
}

impl SkeletonParagraph {
    pub fn new(rows: usize) -> Self {
        let rows = rows.max(1);
        Self {
            rows,
            width: Vec::new(),
            active: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (
                240.0,
                rows as f32 * LINE_HEIGHT + rows.saturating_sub(1) as f32 * LINE_GAP,
            ),
        }
    }

    pub fn widths(mut self, width: Vec<String>) -> Self {
        self.width = width;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub(super) fn row_width(&self, row: usize) -> f32 {
        self.width
            .get(row)
            .map(|value| resolve_width(value, self.size.0))
            .unwrap_or_else(|| {
                if row + 1 == self.rows {
                    self.size.0 * 0.62
                } else {
                    self.size.0
                }
            })
            .clamp(0.0, self.size.0)
    }
}

impl Component for SkeletonParagraph {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        for row in 0..self.rows {
            let y = row as f32 * (LINE_HEIGHT + LINE_GAP);
            draw_placeholder(
                ctx,
                Rect::new(0.0, y, self.row_width(row), LINE_HEIGHT),
                4.0,
                self.active,
            );
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}
