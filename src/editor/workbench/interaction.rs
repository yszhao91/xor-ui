//! 编辑器工作台工具栏、菜单和面板交互。

use super::*;

mod ai;
pub(super) mod collection_scroll;
mod console;
mod hierarchy;
mod host_collection;
mod host_request;
mod keyboard;
mod output_log;
mod panel_hover;
mod project;
pub(super) mod row_scroll;
mod scene;
mod tool_panel;
mod tool_scroll;
mod tool_scroll_lifecycle;
mod viewport_chrome_hover;

impl EditorWorkbench {
    pub(super) fn handle_panel_click(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let Some(point) = event.pointer_position() else {
            return false;
        };
        for (panel_id, panel_rect) in self.dock_layout.get_active_panel_rects() {
            let content_rect = Self::dock_content_rect(panel_rect);
            if !content_rect.contains(point) {
                continue;
            }

            let handled = match panel_id.as_str() {
                "hierarchy" => self.handle_hierarchy_click(ctx, event, content_rect),
                "scene" => self.handle_scene_click(ctx, event, content_rect),
                "project" => self.handle_project_click(ctx, point, content_rect),
                "console" => self.handle_console_click(point, content_rect),
                "output_log" => self.handle_output_log_click(point, content_rect),
                panel_id if self.is_host_panel(panel_id) => {
                    self.handle_host_panel_click(panel_id, ctx, event, content_rect)
                }
                _ => false,
            };
            if handled {
                return true;
            }
        }

        false
    }

    pub(super) fn handle_local_click(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.handle_panel_click(ctx, event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }

    pub(super) fn event_to_local(&self, event: &UiEvent) -> Option<UiEvent> {
        let point = self.transform.event_point_to_local(event)?;
        match event {
            UiEvent::Pointer(pointer) => {
                let mut local = pointer.clone();
                local.x = point.x;
                local.y = point.y;
                Some(UiEvent::Pointer(local))
            }
            UiEvent::Wheel(wheel) => {
                let mut local = wheel.clone();
                local.position = point;
                Some(UiEvent::Wheel(local))
            }
            _ => None,
        }
    }
}
