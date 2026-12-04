//! 原样式控件的独立绘制职责。

use super::*;

#[derive(Debug, Clone)]
pub struct StyledIcon {
    pub icon: SemanticIcon,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub style: StyleProps,
}

impl StyledIcon {
    pub fn new(icon: SemanticIcon, size: f32) -> Self {
        let size = size.max(1.0);
        Self {
            icon,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (size, size),
            style: StyleProps::default(),
        }
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        let width = style.width.unwrap_or(self.size.0).max(1.0);
        let height = style.height.unwrap_or(self.size.1).max(1.0);
        self.size = (width, height);
        self.style = style;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
}

impl Component for StyledIcon {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.style.is_visible() {
            return;
        }

        let theme = current_theme();
        let color = self
            .style
            .apply_opacity(self.style.text.color.unwrap_or(theme.colors.text_primary));
        let icon_size = self.size.0.min(self.size.1).max(1.0);
        let _ = ctx.draw_semantic_icon(self.icon, Point::new(0.0, 0.0), icon_size, color);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
}
