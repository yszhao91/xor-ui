//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Badge {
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
        self.update_size();
        if let Some(status) = self.config.status {
            self.render_status(ctx, status);
            return;
        }
        if self.config.dot {
            ctx.fill_rounded_rect(
                Rect::new(0.0, 0.0, DOT_SIZE, DOT_SIZE),
                DOT_SIZE,
                DOT_SIZE,
                DOT_SIZE / 2.0,
                self.badge_color(),
            );
            return;
        }
        if let Some(text) = self.display_text() {
            self.render_count(ctx, &text);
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
