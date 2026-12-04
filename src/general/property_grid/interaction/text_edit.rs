//! 原Grid到唯一内联Input的Edit委托；资格来自本次实际FocusManager投影。
use super::*;

impl PropertyGrid {
    pub(super) fn dispatch_inline_edit_command(
        &mut self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> Option<EventPropagation> {
        let UiEvent::Edit(command) = event else {
            return None;
        };
        let edit = self.edit.as_mut()?;
        if ctx.has_focus(edit.input.id()) {
            return Some(Component::handle_event(&mut edit.input, ctx, event));
        }
        if !ctx.has_focus(self.id) {
            return Some(EventPropagation::Continue);
        }
        // 首次创建Input时仍由原稳定Grid承接焦点，与原Keyboard委托采用相同所有者。
        // 复用原Input能力与通用意图映射，不改ctx焦点，不形成第二历史/剪贴板执行器。
        if edit
            .input
            .text_edit_state()
            .is_some_and(|state| state.enabled(*command))
        {
            Component::handle_event(&mut edit.input, ctx, &command.input_event());
        }
        Some(EventPropagation::Stop)
    }
}
