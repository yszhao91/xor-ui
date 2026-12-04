//! 宿主工具面板滚动分发先于输入/Dock，拖动不会成为属性作者事务。
use super::super::*;
use crate::core::PointerPhase;
use crate::editor::workbench::state::tool_panel::ToolPanelScrollDrag;
use crate::editor::workbench::state::view_interaction::ViewSource;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_tool_scroll_event(
        &self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.reconcile_tool_scroll(ctx);
        let dragging = self.read_state(|state| {
            state.tool_panel_sessions.values().any(|s| {
                s.scroll_drag
                    .is_some_and(|drag| drag.source.owner == self.component_id)
            })
        });
        if dragging
            && (event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(value) if value.target_id == self.component_id.to_string()))
        {
            self.cancel_owned_tool_scroll(ctx);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return EventPropagation::Continue;
        };
        for (id, bounds) in self.dock_layout.get_active_panel_rects() {
            if !self.is_tool_panel(&id) {
                continue;
            }
            let Some(tab) = self.panel_tab_instance(&id) else {
                continue;
            };
            let panel = Self::dock_content_rect(bounds);
            let handled = self.with_state(|state| {
                let Some(layout) = panels::tool_panel::layout_for_state(&id, panel, state) else {
                    return false;
                };
                let session = state.tool_panel_sessions.get_mut(&id).unwrap();
                session.scroll_y = session.scroll_y.clamp(0.0, layout.max_scroll);
                let Some(metrics) =
                    panels::tool_panel::scrollbar::metrics(&layout, session.scroll_y)
                else {
                    return false;
                };
                if let Some(drag) = session.scroll_drag {
                    if drag.source.owner != self.component_id
                        || ctx.captured_pointer() != Some(self.component_id)
                    {
                        return false;
                    }
                    if event.is_pointer_event(PointerPhase::Move) {
                        session.scroll_y =
                            metrics.offset_after_drag(drag.start_offset, point.y - drag.start_y);
                        return true;
                    }
                } else if dragging {
                    return false;
                }
                if let UiEvent::Wheel(wheel) = event {
                    let viewport = Rect::new(
                        layout.content_clip.x,
                        layout.content_clip.y,
                        layout.content_clip.width + 12.0,
                        layout.content_clip.height,
                    );
                    if !viewport.contains(point) || wheel.delta_y == 0.0 {
                        return false;
                    }
                    let unit = match wheel.wheel_type {
                        crate::core::WheelType::Line => 36.0,
                        crate::core::WheelType::Pixel => 1.0,
                        crate::core::WheelType::Page => viewport.height,
                    };
                    session.scroll_y =
                        (session.scroll_y - wheel.delta_y * unit).clamp(0.0, layout.max_scroll);
                    return true;
                }
                if event.is_primary_pointer_event(PointerPhase::Down)
                    && metrics.track.contains(point)
                {
                    if metrics.thumb.contains(point) {
                        session.scroll_drag = Some(ToolPanelScrollDrag {
                            source: ViewSource {
                                owner: self.component_id,
                                tab,
                            },
                            start_y: point.y,
                            start_offset: session.scroll_y,
                        });
                    } else {
                        session.scroll_y = (session.scroll_y
                            + if point.y < metrics.thumb.y {
                                -metrics.track.height
                            } else {
                                metrics.track.height
                            })
                        .clamp(0.0, layout.max_scroll);
                    }
                    return true;
                }
                false
            });
            if handled {
                if event.is_primary_pointer_event(PointerPhase::Down)
                    && let Some(focused) = ctx.focused()
                {
                    ctx.request_focus(focused);
                }
                if self.read_state(|s| {
                    s.tool_panel_sessions.values().any(|s| {
                        s.scroll_drag
                            .is_some_and(|drag| drag.source.owner == self.component_id)
                    })
                }) {
                    ctx.capture_pointer(self.component_id);
                }
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        if dragging {
            self.cancel_owned_tool_scroll(ctx);
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }
}
