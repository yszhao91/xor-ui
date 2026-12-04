//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Tag {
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
        self.render_local_content(ctx);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.config.visible {
            return EventPropagation::Continue;
        }

        match event {
            _ if event.is_pointer_event(PointerPhase::Enter) => {
                self.hovered = true;
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let hovered = self
                    .event_local_point(event)
                    .is_some_and(|local_pos| self.local_bounds().contains(local_pos));
                self.hovered = hovered;
                if hovered {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local_pos) = self.event_local_point(event) else {
                    return EventPropagation::Continue;
                };
                if !self.local_bounds().contains(local_pos) {
                    return EventPropagation::Continue;
                }

                if self.config.closable && self.is_close_button_hit(local_pos) {
                    self.close();
                    return EventPropagation::Stop;
                }
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        }
    }
}
