//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Checkbox {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        (!self.config.disabled).then(|| crate::core::FocusRegistration::new(self.component_id))
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        self.full_bounds()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_local_content(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if event
            .pointer_position()
            .and_then(|_| self.transform.event_point_to_local(event))
            .is_some_and(|point| self.full_bounds().contains(point))
            && (event.is_primary_pointer_event(PointerPhase::Down)
                || event.is_primary_pointer_event(PointerPhase::Click))
        {
            ctx.request_focus(self.component_id);
        }

        if let UiEvent::Keyboard(keyboard) = event
            && keyboard.is_down()
            && ctx.has_focus(self.component_id)
            && matches!(
                keyboard.key,
                crate::core::KeyCode::Enter | crate::core::KeyCode::Space
            )
        {
            self.toggle();
            return EventPropagation::Stop;
        }

        if self.handle_checkbox_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
