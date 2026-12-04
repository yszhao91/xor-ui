//! 日志文字菜单沿工作台原 ContextMenu 与原生剪贴板桥接。
use super::*;
use crate::EventCtx;
use crate::editor::workbench::context::WorkbenchContextTarget;
use crate::{ContextMenuItem, SemanticIcon, t};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn open_output_log_menu(
        &mut self,
        point: Point,
        target: &WorkbenchContextTarget,
    ) -> bool {
        if !matches!(target, WorkbenchContextTarget::Panel(key) if key == "output_log") {
            return false;
        }
        let text_hit = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .any(|(id, rect)| {
                id == "output_log"
                    && self.read_state(|s| {
                        panels::output_log::row_viewport(Self::dock_content_rect(rect))
                            .text_bounds(
                                s.output_log.visible_line_count(s.output_log_search.value()),
                            )
                            .contains(point)
                    })
            });
        if !text_hit {
            return false;
        }
        let (selected, any) = self.read_state(|s| {
            (
                s.output_log
                    .selected_text(s.output_log_search.value())
                    .is_some(),
                s.output_log.visible_line_count(s.output_log_search.value()) > 0,
            )
        });
        self.open_host_context_menu(
            point,
            vec![
                ContextMenuItem::new("output_log/copy", t("input.copy"))
                    .icon(SemanticIcon::Copy)
                    .shortcut("Ctrl+C")
                    .disabled(!selected),
                ContextMenuItem::new("output_log/select_all", t("input.select_all"))
                    .icon(SemanticIcon::SelectAll)
                    .shortcut("Ctrl+A")
                    .disabled(!any),
            ],
        );
        true
    }
    pub(in crate::editor::workbench) fn handle_output_log_menu(
        &self,
        ctx: &mut EventCtx,
        key: &str,
        target: &WorkbenchContextTarget,
    ) -> bool {
        if !matches!(target, WorkbenchContextTarget::Panel(id) if id == "output_log") {
            return false;
        }
        match key {
            "output_log/copy" => self.copy_output_log(ctx),
            "output_log/select_all" => {
                self.with_state(|s| s.output_log.select_all(s.output_log_search.value()));
                ctx.request_focus(self.read_state(|s| s.output_log.edit_target_id()));
            }
            _ => return false,
        }
        ctx.request_redraw();
        true
    }
}
