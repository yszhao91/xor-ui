//! Dock事件回送原视图命令；拖动捕获仍归Dock自身所有。
use super::*;
impl EditorWorkbench {
    pub(super) fn dispatch_dock_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if self.dispatch_document_tab_event(ctx, event) {
            return true;
        }
        if event.is_pointer_event(xor_ui::core::PointerPhase::Move)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
            || self.dock_layout.is_dragging_panel()
            || event.is_key_down(KeyCode::Escape)
        {
            // Dock自己转换世界坐标；hover、Down以及运行时直接捕获的Move/Up共用同一几何。
            let dock_result = self.dock_layout.handle_event(ctx, event);
            self.consume_dock_header_commands(ctx);
            if dock_result == EventPropagation::Stop {
                return true;
            }
        }

        false
    }
    pub(in crate::editor::workbench) fn consume_dock_header_commands(
        &mut self,
        ctx: &mut crate::EventCtx,
    ) {
        for command in self.dock_layout.take_header_commands() {
            if command.command == "terminal/close" {
                // 原终端执行器在同一状态锁内验证来源并关闭，旧意图不能改指向新活动会话。
                if self.profile.terminal_enabled && command.source_token.is_some() {
                    self.close_terminal(ctx, command.source_token);
                }
            } else if command.source_token.is_none() {
                self.apply_terminal_command(ctx, command.command);
            }
        }
    }
}
