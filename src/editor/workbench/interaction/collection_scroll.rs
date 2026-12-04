//! 项目、层级与宿主集合的统一滑块捕获；唯一行位置属于原面板状态。
use super::super::*;
use crate::core::PointerPhase;
use crate::layout::scrollbar::VerticalScrollMetrics;
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct CollectionScrollDrag {
    panel: String,
    start_y: f32,
    start_offset: f32,
}
impl EditorWorkbench {
    fn collection_geometry(
        &self,
        id: &str,
        rect: Rect,
        state: &state::EditorWorkbenchState,
    ) -> Option<(VerticalScrollMetrics, f32, usize)> {
        if id == "project" {
            let (_, step) = panels::project::scroll_geometry(rect, state);
            return Some((
                panels::project::scrollbar_metrics(rect, state)?,
                step,
                panels::project::effective_scroll_row(rect, state),
            ));
        }
        let tree = if id == "hierarchy" {
            Self::hierarchy_tree_for_state(rect, state)
        } else if state.registered_host_panels.contains_key(id) {
            Self::host_panel_tree_for_state(id, rect, state)
        } else {
            return None;
        };
        Some((
            tree.scrollbar_world_metrics()?,
            tree.config.row_height.max(1.0),
            tree.current_scroll_row(),
        ))
    }
    pub(in crate::editor::workbench) fn dispatch_collection_scroll_event(
        &self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let drag = self.read_state(|s| s.collection_scroll_drag.clone());
        if drag.is_some()
            && (event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_)))
        {
            self.with_state(|s| s.collection_scroll_drag = None);
            ctx.release_pointer(self.component_id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let wheel = if let UiEvent::Wheel(w) = event {
            Some(w)
        } else {
            None
        };
        let point = event
            .pointer_position()
            .and_then(|p| self.transform.world_point_to_local(p));
        let Some(point) = point else {
            return EventPropagation::Continue;
        };
        let down = event.is_primary_pointer_event(PointerPhase::Down);
        let moving = event.is_pointer_event(PointerPhase::Move);
        if !down && wheel.is_none() && !(moving && drag.is_some()) {
            return EventPropagation::Continue;
        }
        for (id, panel_rect) in self.dock_layout.get_active_panel_rects() {
            if drag.as_ref().is_some_and(|d| d.panel != id) {
                continue;
            }
            let rect = Self::dock_content_rect(panel_rect);
            let Some((metrics, step, current)) =
                self.read_state(|s| self.collection_geometry(&id, rect, s))
            else {
                continue;
            };
            let offset = if let Some(d) = drag.as_ref() {
                metrics.offset_after_drag(d.start_offset, point.y - d.start_y)
            } else if let Some(w) = wheel {
                if !rect.contains(point) || w.delta_y == 0.0 {
                    continue;
                }
                let unit = match w.wheel_type {
                    crate::core::WheelType::Line => step * 3.0,
                    crate::core::WheelType::Pixel => 1.0,
                    crate::core::WheelType::Page => metrics.track.height,
                };
                (current as f32 * step - w.delta_y * unit).clamp(0.0, metrics.max_offset)
            } else if metrics.track.contains(point) {
                // 滚动槽不夺取搜索/命令输入焦点，避免 Down 后的自动 Blur 取消捕获。
                if let Some(focused) = ctx.focused() {
                    ctx.request_focus(focused);
                }
                if metrics.thumb.contains(point) {
                    self.with_state(|s| {
                        s.collection_scroll_drag = Some(CollectionScrollDrag {
                            panel: id.clone(),
                            start_y: point.y,
                            start_offset: current as f32 * step,
                        })
                    });
                    ctx.capture_pointer(self.component_id);
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
                (current as f32 * step
                    + if point.y < metrics.thumb.y {
                        -metrics.track.height
                    } else {
                        metrics.track.height
                    })
                .clamp(0.0, metrics.max_offset)
            } else {
                continue;
            };
            let mut row = (offset / step).round() as usize;
            if row == current
                && let Some(w) = wheel
            {
                row = if w.delta_y < 0.0 {
                    current
                        .saturating_add(1)
                        .min((metrics.max_offset / step).round() as usize)
                } else {
                    current.saturating_sub(1)
                };
            }
            self.with_state(|s| match id.as_str() {
                "project" => s.asset_scroll_row = row,
                "hierarchy" => s.hierarchy_scroll_row = row,
                _ => {
                    s.host_panel_scroll_rows.insert(id.clone(), row);
                }
            });
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if drag.is_some() {
            self.with_state(|s| s.collection_scroll_drag = None);
            ctx.release_pointer(self.component_id);
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }
}
