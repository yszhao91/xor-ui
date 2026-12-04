//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Progress {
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
        match self.config.progress_type {
            ProgressType::Line => self.render_line(ctx),
            ProgressType::Circle => self.render_arc(ctx, -FRAC_PI_2, TAU),
            ProgressType::Dashboard => self.render_arc(ctx, PI * 0.75, PI * 1.5),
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
