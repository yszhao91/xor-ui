//! 生命周期先按原目标送达；弹层只能拦截输入，不能截断旧正文的失焦清理。
use super::super::*;
impl EditorWorkbench {
    pub(super) fn dispatch_workbench_event(
        &mut self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.reconcile_ai_action_hover(ctx, Some(event));
        self.revoke_menu_edit_source(ctx, event);
        if matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_))
            && (self.prompt_dialog.input_lifecycle(ctx, event)
                || self.picker.input_lifecycle(ctx, event)
                || self.dispatch_runtime_input_lifecycle(ctx, event)
                || self.dispatch_text_document_event(ctx, event)
                || self.dispatch_body_lifecycle(ctx, event)
                || self.dispatch_toolbar_lifecycle(ctx, event))
        {
            return EventPropagation::Stop;
        }
        if self.dispatch_file_menu_edit(ctx, event) {
            return EventPropagation::Stop;
        }
        // 已声明的工作台快捷键必须先于普通 Input，否则 Ctrl+Shift+P 会被正文吞掉。
        // 模态、菜单及原生游戏/飞行输入仍保留原优先级。
        if self.embedded_text_surface_allowed()
            && self.focused_canvas_id(ctx.focused()).as_deref() != Some("xor-editor-game")
            && !self.scene_navigation_owns_keys(ctx, event)
            && self.dispatch_workspace_key(ctx, event)
        {
            return EventPropagation::Stop;
        }
        // 关闭命令面板后，场景仍使用原领域命令；其它未声明文字能力的面板不能冒充场景。
        if self.embedded_text_surface_allowed()
            && let UiEvent::Edit(command) = event
            && (ctx.focused().is_none() || self.focused_canvas_id(ctx.focused()).is_some())
        {
            self.apply_menu_result(ctx, Some(command.menu_key().into()), None);
            return EventPropagation::Stop;
        }
        let chat_scope = self.chat_scope_for_event(ctx, event);
        let propagation = self.route_workbench_event(ctx, event);
        if let Some(scope) = chat_scope {
            self.end_chat_scope(scope);
        }
        self.observe_project_file_tooltip(ctx, event);
        self.reconcile_toolbar_hover(ctx, None);
        propagation
    }
}
