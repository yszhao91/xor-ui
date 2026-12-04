//! 工作台固定行视口的捕获、拖动、页跳；滚动位置仍属于原 Console/OutputLog 会话。
use super::super::*;
use crate::core::PointerPhase;

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct RowScrollDrag {
    panel: &'static str,
    start_y: f32,
    start_offset: f32,
}

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_row_scroll_event(
        &self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if let UiEvent::Wheel(wheel) = event {
            let Some(point) = self.transform.world_point_to_local(wheel.position) else {
                return EventPropagation::Continue;
            };
            for (id, rect) in self.dock_layout.get_active_panel_rects() {
                if !matches!(id.as_str(), "console" | "output_log") {
                    continue;
                }
                let rect = Self::dock_content_rect(rect);
                let handled = self.with_state(|state| {
                    let (view, total, bottom) = if id == "console" {
                        (
                            panels::console::row_viewport(rect),
                            state.console.visible_line_count(),
                            state.console.scroll_rows(),
                        )
                    } else {
                        (
                            panels::output_log::row_viewport(rect),
                            state
                                .output_log
                                .visible_line_count(state.output_log_search.value()),
                            state.output_log.scroll_rows(),
                        )
                    };
                    if !view.bounds.contains(point)
                        || view.max_rows(total) == 0
                        || wheel.delta_y == 0.0
                    {
                        return false;
                    }
                    let unit = match wheel.wheel_type {
                        crate::core::WheelType::Line => 3.0,
                        crate::core::WheelType::Pixel => 1.0 / view.row_height,
                        crate::core::WheelType::Page => view.capacity() as f32,
                    };
                    let step = (wheel.delta_y.abs() * unit).round().max(1.0) as usize;
                    let next = if wheel.delta_y > 0.0 {
                        bottom.saturating_add(step)
                    } else {
                        bottom.saturating_sub(step)
                    };
                    if id == "console" {
                        state.console.set_scroll_rows(next, view.capacity());
                    } else {
                        state.output_log.set_scroll_rows(
                            next,
                            view.capacity(),
                            state.output_log_search.value(),
                        );
                    }
                    true
                });
                if handled {
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
            }
        }
        let drag = self.read_state(|s| s.row_scroll_drag.clone());
        if drag.is_some()
            && (event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_)))
        {
            self.with_state(|s| s.row_scroll_drag = None);
            ctx.release_pointer(self.component_id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return EventPropagation::Continue;
        };
        let down = event.is_primary_pointer_event(PointerPhase::Down);
        let moving = event.is_pointer_event(PointerPhase::Move);
        if !down && !(moving && drag.is_some()) {
            return EventPropagation::Continue;
        }
        for (id, rect) in self.dock_layout.get_active_panel_rects() {
            let panel = match id.as_str() {
                "console" => "console",
                "output_log" => "output_log",
                _ => continue,
            };
            if drag.as_ref().is_some_and(|d| d.panel != panel) {
                continue;
            }
            let rect = Self::dock_content_rect(rect);
            let handled = self.with_state(|state| {
                let (view, total, bottom) = if panel == "console" {
                    (
                        panels::console::row_viewport(rect),
                        state.console.visible_line_count(),
                        state.console.scroll_rows(),
                    )
                } else {
                    (
                        panels::output_log::row_viewport(rect),
                        state
                            .output_log
                            .visible_line_count(state.output_log_search.value()),
                        state.output_log.scroll_rows(),
                    )
                };
                let Some(metrics) = view.scrollbar(total, bottom) else {
                    return false;
                };
                let top_offset = if let Some(drag) = drag.as_ref() {
                    metrics.offset_after_drag(drag.start_offset, point.y - drag.start_y)
                } else if metrics.track.contains(point) {
                    if metrics.thumb.contains(point) {
                        state.row_scroll_drag = Some(RowScrollDrag {
                            panel,
                            start_y: point.y,
                            start_offset: metrics.max_offset
                                - bottom.min(view.max_rows(total)) as f32 * view.row_height,
                        });
                        return true;
                    }
                    (metrics.max_offset - bottom as f32 * view.row_height
                        + if point.y < metrics.thumb.y {
                            -view.bounds.height
                        } else {
                            view.bounds.height
                        })
                    .clamp(0.0, metrics.max_offset)
                } else {
                    return false;
                };
                let next = ((metrics.max_offset - top_offset) / view.row_height).round() as usize;
                if panel == "console" {
                    state.console.set_scroll_rows(next, view.capacity());
                } else {
                    state.output_log.set_scroll_rows(
                        next,
                        view.capacity(),
                        state.output_log_search.value(),
                    );
                }
                true
            });
            if handled {
                if down && let Some(focused) = ctx.focused() {
                    // 滚动不结束文本编辑；否则随后的 Blur 会取消刚建立的滑块捕获。
                    ctx.request_focus(focused);
                }
                if self.read_state(|s| s.row_scroll_drag.is_some()) {
                    ctx.capture_pointer(self.component_id);
                }
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        // 停靠或隐藏面板后不得留下无法释放的捕获。
        if drag.is_some() {
            self.with_state(|s| s.row_scroll_drag = None);
            ctx.release_pointer(self.component_id);
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }
}
