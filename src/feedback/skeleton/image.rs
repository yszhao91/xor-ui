//! 原所有者的image职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone)]
pub struct SkeletonImage {
    pub size: Size,
    pub active: bool,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
}

impl Default for SkeletonImage {
    fn default() -> Self {
        Self::new(Size::Middle)
    }
}

impl SkeletonImage {
    pub fn new(size: Size) -> Self {
        Self {
            size,
            active: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub(super) fn dimension(&self) -> f32 {
        match self.size {
            Size::Small => 64.0,
            Size::Middle => 96.0,
            Size::Large => 128.0,
        }
    }
}

impl Component for SkeletonImage {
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
        let size = self.dimension();
        Rect::new(0.0, 0.0, size, size)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let size = self.dimension();
        draw_placeholder(ctx, Rect::new(0.0, 0.0, size, size), 8.0, self.active);

        let icon_size = (size * 0.34).max(20.0);
        let x = (size - icon_size) / 2.0;
        let y = (size - icon_size) / 2.0;
        ctx.stroke_rounded_rect(
            Rect::new(x, y, icon_size, icon_size),
            4.0,
            1.0,
            theme.colors.border,
            None,
        );
        ctx.fill_rounded_rect(
            Rect::new(
                x + icon_size * 0.18,
                y + icon_size * 0.62,
                icon_size * 0.64,
                3.0,
            ),
            icon_size * 0.64,
            3.0,
            1.5,
            theme.colors.border,
        );
        ctx.fill_rounded_rect(
            Rect::new(x + icon_size * 0.22, y + icon_size * 0.24, 5.0, 5.0),
            5.0,
            5.0,
            2.5,
            theme.colors.border,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}
