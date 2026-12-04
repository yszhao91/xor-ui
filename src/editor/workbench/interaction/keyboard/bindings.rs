//! 快捷键与顶部/右键菜单复用同一个执行入口。

use super::*;

impl EditorWorkbench {
    pub(super) fn dispatch_host_shortcut(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        key: KeyCode,
        command_modifier: bool,
        shift: bool,
    ) -> bool {
        // 同一按键可由不同模式拥有；必须先筛模式，不能让其它模式的首条绑定吞键。
        let binding = self.read_state(|state| {
            self.profile
                .interaction
                .shortcuts
                .iter()
                .find(|binding| {
                    binding.matches(key, command_modifier, shift)
                        && binding.allows_mode(state.scene_edit_modes.active().as_str())
                })
                .copied()
        });
        let Some(binding) = binding else {
            return self
                .profile
                .interaction
                .shortcuts
                .iter()
                .any(|binding| binding.matches(key, command_modifier, shift));
        };
        if binding.viewport_only
            && ctx.focused().is_some()
            && self.focused_canvas_id(ctx.focused()).is_none()
        {
            return false;
        }
        if matches!(
            binding.command,
            "edit/cut" | "edit/copy" | "edit/paste" | "edit/select_all"
        ) && ctx
            .focused()
            .and_then(|id| crate::core::editing::state_for_target(self, id))
            .is_none()
            && !self.read_state(|s| {
                s.menu_item_states()
                    .any(|state| state.command == binding.command && !state.disabled)
            })
        {
            // 产品文字绑定没有目标时不发空宿主命令；领域已有可用动作仍走原路由。
            return true;
        }
        let allowed = self.read_state(|state| {
            binding.allows_mode(state.scene_edit_modes.active().as_str())
                && (!binding.requires_selection || !state.selected_entity_ids.is_empty())
                && !state
                    .menu_item_states()
                    .any(|item| item.command == binding.command && item.disabled)
        });
        if !allowed {
            return true;
        }
        if binding.command == "edit/rename" {
            if self.read_state(|state| state.selected_entity_ids.len() == 1) {
                self.open_rename_prompt(ctx, self.selected_entity_id());
            }
        } else {
            self.apply_menu_result(ctx, Some(binding.command.to_owned()), None);
        }
        true
    }

    /// UI 工具切换只取消工具草稿，不允许顺带弹出宿主编辑模式。
    pub(in crate::editor::workbench) fn dispatch_tool_cancel(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
    ) {
        if let Some(binding) = self
            .profile
            .interaction
            .shortcuts
            .iter()
            .find(|binding| binding.matches(KeyCode::Escape, false, false))
        {
            self.dispatch_host_command(
                ctx,
                EditorWorkbenchCommand::new(binding.command)
                    .with_payload(serde_json::json!({"interaction_scope":"tool"}).to_string()),
            );
        }
    }

    /// 只重复同一模式的工具，不重放删除、粘贴、建特征等文档修改。
    pub fn repeatable_tool_command(&self) -> Option<String> {
        self.read_state(|state| {
            state
                .last_tool_command
                .as_ref()
                .filter(|(mode, _)| mode == state.scene_edit_modes.active())
                .map(|(_, command)| command.clone())
        })
    }
}
