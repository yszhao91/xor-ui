//! 原样式控件的独立绘制职责。

use super::*;

#[derive(Debug, Clone)]
pub struct StyledSurface {
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub style: StyleProps,
}

impl StyledSurface {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            style: StyleProps::default(),
        }
    }

    pub fn from_rect(rect: Rect) -> Self {
        Self::new(rect.width, rect.height).position(rect.x, rect.y)
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        self.size = (
            style.width.unwrap_or(self.size.0),
            style.height.unwrap_or(self.size.1),
        );
        self.style = style;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
}

impl Component for StyledSurface {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.style.is_visible() {
            return;
        }

        let width = self.style.width.unwrap_or(self.size.0);
        let height = self.style.height.unwrap_or(self.size.1);
        let radius = self.style.border.radius.unwrap_or(0.0);
        let bounds = Rect::new(0.0, 0.0, width, height);

        if self.style.clips_overflow() {
            ctx.push_clip(bounds);
        }

        if let Some(background) = self.style.background {
            ctx.fill_rounded_rect(
                bounds,
                width,
                height,
                radius,
                self.style.apply_opacity(background),
            );
        }

        let border_width = self.style.border.width.unwrap_or(0.0);
        if border_width > 0.0 && self.style.border.line_style != Some(BorderLineStyle::None) {
            let theme = current_theme();
            let border_color = self
                .style
                .apply_opacity(self.style.border.color.unwrap_or(theme.colors.border));
            let dash = border_dash_pattern(&self.style);
            ctx.stroke_rounded_rect(bounds, radius, border_width, border_color, dash);
        }

        if self.style.clips_overflow() {
            ctx.pop_clip();
        }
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
