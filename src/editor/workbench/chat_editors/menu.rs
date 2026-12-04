//! Chat标题菜单复用原ContextMenu，动作保留发起视图。
use super::*;
use crate::{
    ContextMenuItem,
    core::{EventCtx, Point},
};
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn open_chat_actions_at(
        &mut self,
        ctx: &mut EventCtx,
        point: Point,
    ) -> bool {
        if self.context_menu.is_open() {
            return false;
        }
        let (id, source) = self.read_state(|s| {
            (
                s.routed_chat_editor
                    .clone()
                    .unwrap_or_else(|| "ai_assistant".into()),
                s.ai_transcript.edit_target_id(),
            )
        });
        self.context_target = Some(context::WorkbenchContextTarget::Panel(id));
        self.open_host_context_menu(
            point,
            vec![
                ContextMenuItem::new("chat/new_session", "新建 Chat")
                    .icon(crate::SemanticIcon::Plus),
                ContextMenuItem::new("chat/new_editor", "新建 Chat 编辑器")
                    .icon(crate::SemanticIcon::Assistant),
                ContextMenuItem::separator(),
                ContextMenuItem::new("chat/move_left", "将 Chat 移到左侧栏")
                    .command(format!("chat/move_left/{source}"))
                    .disabled(self.chat_position_target("move_left").is_none())
                    .icon(crate::SemanticIcon::SidebarLeft),
                ContextMenuItem::new("chat/move_right", "将 Chat 移到右侧栏")
                    .command(format!("chat/move_right/{source}"))
                    .disabled(self.chat_position_target("move_right").is_none())
                    .icon(crate::SemanticIcon::SidebarRight),
            ],
        );
        ctx.request_redraw();
        true
    }
    pub(in crate::editor::workbench) fn handle_chat_menu(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
        target: &context::WorkbenchContextTarget,
    ) -> bool {
        let Some(action) = key.strip_prefix("chat/") else {
            return false;
        };
        if let Some((action, source)) = action.split_once('/')
            && matches!(action, "move_left" | "move_right")
        {
            if let context::WorkbenchContextTarget::Panel(id) = target
                && self.chat_menu_source_matches(id, source)
            {
                self.move_existing_chat_view(ctx, id, action);
            }
            return true;
        }
        if matches!(action, "move_left" | "move_right") {
            // 无原菜单来源资格的动作不能回退到默认助手或宿主。
            return true;
        }
        let mut command = EditorWorkbenchCommand::new(format!("ai/{action}"));
        if action == "new_session"
            && let context::WorkbenchContextTarget::Panel(id) = target
        {
            let draft = if id.starts_with("chat:") {
                self.read_state(|s| {
                    s.chat_editors
                        .get(id)
                        .map(|v| v.input.value().to_owned())
                        .unwrap_or_default()
                })
            } else {
                self.ai_input_draft()
            };
            command = command.with_payload(serde_json::json!({"draft":draft}).to_string());
            if id.starts_with("chat:") {
                command = EditorWorkbenchCommand::new("ai/editor_command").with_payload(
                    serde_json::json!({"view_id":id,"key":command.key,"payload":command.payload})
                        .to_string(),
                );
            }
        }
        self.dispatch_host_command(ctx, command);
        true
    }
}
