//! 视口模式按钮的悬停投影；只记录稳定命令身份，不另存选择状态或布局矩形。
use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn reconcile_viewport_chrome_hover(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) {
        let leaving = event.is_pointer_event(xor_ui::core::PointerPhase::Leave)
            || matches!(event, UiEvent::Window(xor_ui::core::WindowEvent::Unfocused));
        let covered = self.menu.current_open_key().is_some()
            || self.context_menu.is_open()
            || self.asset_picker.is_open()
            || self.picker.is_open()
            || self.prompt_dialog.is_open()
            || self.command_palette.is_open()
            || self.document_close_dialog.is_open();
        if !leaving && !covered && event.pointer_position().is_none() {
            return;
        }
        let command = if leaving || covered {
            None
        } else {
            let point = self.transform.event_point_to_local(event);
            self.dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(id, rect)| (id == "scene").then_some(Self::dock_content_rect(rect)))
                .and_then(|rect| {
                    point.and_then(|point| {
                        self.read_state(|state| {
                            panels::viewport_chrome_command_at(rect, state, point)
                        })
                    })
                })
        };
        let changed = self.with_state(|state| {
            if state.hovered_viewport_command == command {
                return false;
            }
            state.hovered_viewport_command = command;
            true
        });
        if changed {
            ctx.request_redraw();
        }
    }
}
