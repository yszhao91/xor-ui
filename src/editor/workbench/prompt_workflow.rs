//! 工作台文本确认弹窗到宿主语义命令的路由。

use serde_json::json;
use xor_ui::core::EventCtx;

use super::*;

impl EditorWorkbench {
    pub(super) fn dispatch_prompt_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let propagation = Component::handle_event(&mut self.prompt_dialog, ctx, event);
        if self.consume_prompt_result(ctx) {
            return EventPropagation::Stop;
        }
        propagation
    }

    /// 普通派发和指针捕获回传只消费一次同一结果。
    pub(super) fn consume_prompt_result(&mut self, ctx: &mut EventCtx) -> bool {
        if let Some(result) = self.prompt_dialog.take_result() {
            if result.command_key.starts_with("project/") {
                self.finish_project_file_prompt(
                    &result.command_key,
                    &result.subject_id,
                    &result.value,
                );
                ctx.request_redraw();
                return true;
            }
            let payload = if result.command_key == "hierarchy/create_folder" {
                json!({
                    "parent_id": result.subject_id,
                    "name": result.value,
                })
            } else {
                json!({
                    "entity_id": result.subject_id,
                    "name": result.value,
                })
            };
            self.dispatch_action(EditorAction::QueueHostCommand(
                EditorWorkbenchCommand::new(result.command_key).with_payload(payload.to_string()),
            ));
            ctx.request_redraw();
            return true;
        }
        false
    }

    pub(super) fn open_rename_prompt(&mut self, ctx: &mut EventCtx, entity_id: String) {
        let name = self.read_state(|state| {
            state
                .entities
                .iter()
                .find(|entity| entity.id == entity_id)
                .map_or_else(|| entity_id.clone(), |entity| entity.label.clone())
        });
        self.prompt_dialog
            .open(ctx, t("editor.rename"), "edit/rename", entity_id, name);
    }

    pub(super) fn open_folder_prompt(&mut self, ctx: &mut EventCtx, parent_id: String) {
        self.prompt_dialog.open(
            ctx,
            t("editor.create_folder"),
            "hierarchy/create_folder",
            parent_id,
            t("editor.create_folder"),
        );
    }
}
