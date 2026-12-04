//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Radio {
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
            self.config.checked = true;
            return EventPropagation::Stop;
        }
        if self.handle_radio_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

impl Component for RadioGroup {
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
        self.size = self.measure_size();
        self.render_local_content(ctx);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.handle_group_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

impl Component for RadioButton {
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
            self.config.checked = true;
            return EventPropagation::Stop;
        }
        if self.handle_radio_button_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
