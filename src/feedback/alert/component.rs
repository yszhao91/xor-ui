//! 原Alert生命周期，绘制和关闭命中复用实际几何。
use super::*;
impl Component for Alert {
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
        self.actual_bounds()
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_alert(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.closed {
            return EventPropagation::Continue;
        }
        if event.is_primary_pointer_event(PointerPhase::Click) {
            let Some(point) = self.transform.event_point_to_local(event) else {
                return EventPropagation::Continue;
            };
            if !self.actual_bounds().contains(point) {
                return EventPropagation::Continue;
            }
            if self
                .alert_layout()
                .close
                .is_some_and(|close| close.contains(point))
            {
                self.close();
                ctx.request_redraw();
            }
            return EventPropagation::Stop;
        }
        if event.is_pointer_event(PointerPhase::Move)
            || event.is_pointer_event(PointerPhase::Enter)
            || event.is_pointer_event(PointerPhase::Leave)
        {
            let hovered = !event.is_pointer_event(PointerPhase::Leave)
                && self
                    .transform
                    .event_point_to_local(event)
                    .is_some_and(|point| self.actual_bounds().contains(point));
            let changed = self.hovered != hovered;
            self.hovered = hovered;
            if changed {
                ctx.request_redraw();
            }
            return if hovered || changed {
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            };
        }
        EventPropagation::Continue
    }
}
