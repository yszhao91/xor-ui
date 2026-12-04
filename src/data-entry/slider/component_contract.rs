//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Slider {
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
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_local_content(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.config.disabled {
            return EventPropagation::Continue;
        }

        let handled = self.handle_pointer_event(event);
        if handled && event.is_primary_pointer_event(PointerPhase::Down) {
            ctx.request_focus(self.component_id);
            ctx.capture_pointer(self.component_id);
        }
        if event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
        {
            ctx.release_pointer(self.component_id);
        }

        if let UiEvent::Keyboard(keyboard) = event
            && keyboard.is_down()
            && ctx.has_focus(self.component_id)
            && !self.is_range
        {
            let direction = match keyboard.key {
                crate::core::KeyCode::Left | crate::core::KeyCode::Down => -1.0,
                crate::core::KeyCode::Right | crate::core::KeyCode::Up => 1.0,
                _ => 0.0,
            };
            if direction != 0.0 {
                let step = self.config.step.unwrap_or(1.0);
                self.value = self.apply_step(self.value + direction * step);
                return EventPropagation::Stop;
            }
        }

        if handled {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
