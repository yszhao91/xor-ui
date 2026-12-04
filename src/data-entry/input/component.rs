//! 原Input单一组件接口、焦点/捕获与绘制装配。
use super::*;

impl Component for Input {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        (!self.config.disabled).then(|| crate::core::FocusRegistration::new(self.component_id))
    }

    fn text_edit_state(&self) -> Option<crate::core::TextEditState> {
        Some(self.edit_menu_state())
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.pointer_selection_anchor = None;
        self.click_selection = Default::default();
        self.textarea.drag = None;
        self.hovered = false;
        if !self.focused {
            self.state = InputState::Normal;
        }
        ctx.release_pointer(self.component_id);
        ctx.request_redraw();
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if let Some(menu) = self.context_menu.as_mut() {
            visitor(menu.as_mut());
        }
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
        if let Some(menu) = self.context_menu.as_mut() {
            Component::render(menu.as_mut(), ctx);
        }
    }
    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        // 原Input的目标生命周期先清理焦点/IME；它自己的文字菜单不能截断Blur。
        if matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_)) {
            return self.handle_editing_event(ctx, event);
        }
        if let UiEvent::Edit(command) = event {
            if !ctx.has_focus(self.component_id) {
                return EventPropagation::Continue;
            }
            if self.edit_menu_state().enabled(*command) {
                self.handle_editing_event(ctx, &command.input_event());
            }
            return EventPropagation::Stop;
        }
        if self.handle_text_context_menu(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        self.handle_editing_event(ctx, event)
    }
}

#[cfg(test)]
#[path = "component/own_menu_lifecycle_tests.rs"]
mod own_menu_lifecycle_tests;
