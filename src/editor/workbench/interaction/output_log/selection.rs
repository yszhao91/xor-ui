//! 日志正文独占拖选捕获；搜索输入框、滚动条与 Dock 继续走原有路由。
use super::*;
use crate::core::{CursorIcon, WindowEvent};
use crate::editor::workbench::state::output_log::LogSelection;
use crate::{EventCtx, PointerPhase};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_output_log_selection(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let target = self.read_state(|s| s.output_log.edit_target_id());
        // 状态共享不代表这个宿主持有日志页；必须先按原Dock/Runtime核验再消费任何瞬态状态。
        // 本窗隐藏的原目标仍能凭原焦点/捕获收尾，别的文本浮窗不能清除原日志拖选。
        if !self.dock_layout.contains_tab_key("output_log")
            && !ctx.has_focus(target)
            && ctx.captured_pointer() != Some(target)
        {
            return false;
        }
        if self.with_state(|s| s.output_log.take_cancelled_drag()) {
            ctx.release_pointer(target);
        }
        let panel = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == "output_log").then(|| Self::dock_content_rect(rect)));
        let point = self.transform.event_point_to_local(event);
        let hit_body = panel.zip(point).is_some_and(|(rect, point)| {
            self.read_state(|s| {
                panels::output_log::row_viewport(rect)
                    .text_bounds(s.output_log.visible_line_count(s.output_log_search.value()))
                    .contains(point)
            })
        });
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.with_state(|s| {
                s.output_log.selection.suppress_click = false;
                if !hit_body {
                    s.output_log.selection.active = false;
                }
            });
        }
        let dragging = self.read_state(|s| s.output_log.selection.dragging);
        if matches!(event, UiEvent::Window(WindowEvent::Unfocused)) || panel.is_none() {
            self.with_state(|s| s.output_log.selection.dragging = false);
            if dragging {
                ctx.release_pointer(target);
            }
            return false;
        }
        if self.with_state(|s| s.output_log.dispatch_text_edit(ctx, event))
            == EventPropagation::Stop
        {
            return true;
        }
        if dragging && event.is_primary_pointer_event(PointerPhase::Up) {
            self.with_state(|s| {
                s.output_log.selection.dragging = false;
                s.output_log.selection.suppress_click = true;
            });
            ctx.release_pointer(target);
            return true;
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && self.read_state(|s| s.output_log.selection.suppress_click)
        {
            self.with_state(|s| s.output_log.selection.suppress_click = false);
            return true;
        }
        let Some((panel, point)) = panel.zip(point) else {
            return false;
        };
        if !dragging && !hit_body {
            return false;
        }
        if dragging && event.is_pointer_event(PointerPhase::Move) {
            self.with_state(|s| {
                let view = panels::output_log::row_viewport(panel);
                let rows = s.output_log.scroll_rows();
                let next = if point.y < view.bounds.y {
                    rows.saturating_add(1)
                } else if point.y > view.bounds.bottom() {
                    rows.saturating_sub(1)
                } else {
                    rows
                };
                if next != rows {
                    s.output_log.set_scroll_rows(
                        next,
                        view.capacity(),
                        s.output_log_search.value(),
                    );
                }
                if let Some(cursor) = panels::output_log::text::hit(s, panel, point) {
                    s.output_log.selection.cursor = cursor;
                }
                s.output_log.pause_follow();
            });
            ctx.set_cursor(CursorIcon::Text);
            return true;
        }
        if event.is_pointer_event(PointerPhase::Move) {
            ctx.set_cursor(CursorIcon::Text);
            return true;
        }
        if !event.is_primary_pointer_event(PointerPhase::Down) {
            return false;
        }
        let Some(cursor) = self.read_state(|s| panels::output_log::text::hit(s, panel, point))
        else {
            return false;
        };
        self.with_state(|s| {
            let anchor = if event.pointer_modifiers().shift && s.output_log.selection.active {
                s.output_log.selection.anchor
            } else {
                cursor
            };
            s.output_log.selection = LogSelection {
                source_query: s.output_log_search.value().to_owned(),
                anchor,
                cursor,
                dragging: true,
                active: true,
                suppress_click: false,
            };
            s.output_log.pause_follow();
        });
        ctx.request_focus(target);
        ctx.capture_pointer(target);
        ctx.set_cursor(CursorIcon::Text);
        true
    }

    pub(in crate::editor::workbench) fn copy_output_log(&self, ctx: &mut EventCtx) {
        if let Some(text) =
            self.read_state(|s| s.output_log.selected_text(s.output_log_search.value()))
        {
            ctx.write_clipboard_text(text);
        }
    }
}
