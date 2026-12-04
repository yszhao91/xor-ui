//! 页签点击提交稳定会话身份；翻页与滚轮仅改变可见范围。
use super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_workspace_tabs(
        &mut self,
        ctx: &mut xor_ui::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let rect = self.workspace_tab_rect();
        let Some(local) = self.event_to_local(event) else {
            return EventPropagation::Continue;
        };
        let Some(point) = local.pointer_position() else {
            return EventPropagation::Continue;
        };
        if rect.height == 0.0 || !rect.contains(point) {
            if self.workspace_tabs.hovered.take().is_some() {
                ctx.request_redraw();
            }
            return EventPropagation::Continue;
        }
        let capacity = self.workspace_tab_capacity();
        let maximum = self.workspace_tabs.tabs.len().saturating_sub(capacity);
        if event.is_pointer_event(xor_ui::PointerPhase::Move) {
            let hovered = (0..capacity)
                .find(|index| self.workspace_tab_bounds(*index).contains(point))
                .and_then(|index| {
                    self.workspace_tabs
                        .tabs
                        .get(self.workspace_tabs.offset + index)
                })
                .map(|tab| tab.id.clone());
            if self.workspace_tabs.hovered != hovered {
                self.workspace_tabs.hovered = hovered;
                ctx.request_redraw();
            }
        } else if let UiEvent::Wheel(wheel) = &local {
            if wheel.delta_y < 0.0 {
                self.workspace_tabs.offset = (self.workspace_tabs.offset + 1).min(maximum);
            } else if wheel.delta_y > 0.0 {
                self.workspace_tabs.offset = self.workspace_tabs.offset.saturating_sub(1);
            }
            ctx.request_redraw();
        } else if event.is_primary_pointer_event(xor_ui::PointerPhase::Click) {
            if maximum > 0 && point.x >= rect.right() - 56.0 {
                if point.x < rect.right() - 28.0 {
                    self.workspace_tabs.offset = self.workspace_tabs.offset.saturating_sub(1);
                } else {
                    self.workspace_tabs.offset = (self.workspace_tabs.offset + 1).min(maximum);
                }
            } else {
                for index in 0..capacity {
                    let bounds = self.workspace_tab_bounds(index);
                    if bounds.contains(point) {
                        if let Some(tab) = self
                            .workspace_tabs
                            .tabs
                            .get(self.workspace_tabs.offset + index)
                        {
                            let key = if point.x >= bounds.right() - 28.0 {
                                "workspace/close"
                            } else {
                                "workspace/activate"
                            };
                            self.queue_host_command(EditorWorkbenchCommand::new(key).with_payload(
                                serde_json::json!({"session_id": tab.id}).to_string(),
                            ));
                        }
                        break;
                    }
                }
            }
            ctx.request_redraw();
        }
        EventPropagation::Stop
    }
}
