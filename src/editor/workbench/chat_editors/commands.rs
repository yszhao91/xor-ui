//! Chat位置是视图命令；中央新编辑器由宿主创建新会话后装配。
use super::*;
use crate::core::EventCtx;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_chat_editor_key(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if self.context_menu.is_open() || self.prompt_dialog.is_open() {
            return false;
        }
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if !key.is_down() || key.repeat || !(key.ctrl || key.meta) || key.alt || key.shift {
            return false;
        }
        let view = self.read_state(|s| s.routed_chat_editor.clone());
        if key.key == crate::KeyCode::W
            && let Some(id) = view
        {
            self.dock_layout.close_tab_by_key(&id);
            ctx.clear_focus();
            ctx.request_redraw();
            return true;
        }
        if key.key == crate::KeyCode::N && self.read_state(|s| s.ai_input.focused) {
            let draft = self.ai_input_draft();
            self.queue_host_command(
                EditorWorkbenchCommand::new("ai/new_session")
                    .with_payload(serde_json::json!({"draft":draft}).to_string()),
            );
            ctx.request_redraw();
            return true;
        }
        false
    }

    pub(in crate::editor::workbench) fn apply_chat_position_command(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
    ) -> bool {
        let action = match key {
            "ai/move_left" => "move_left",
            "ai/move_right" => "move_right",
            _ => return false,
        };
        // 顶部全局动作仍指默认助手；视图菜单必须显式传入原发起 Tab。
        if self.show_panel_raw("ai_assistant") {
            self.move_existing_chat_view(ctx, "ai_assistant", action);
        }
        true
    }
}
