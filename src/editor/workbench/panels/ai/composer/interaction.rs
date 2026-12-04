//! 确认补全只替换当前真实词段，不提交AI请求；浮层优先于下层Dock命中。
use super::*;
use crate::editor::workbench::state::view_interaction::ViewSource;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_ai_completion_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.ai_panel_rect().is_none() {
            self.with_state(|s| s.ai_completion_press.cancel_owned(self.component_id));
            if self.read_state(|s| s.ai_composer.drag.is_some()) {
                self.cancel_ai_completion_scroll(ctx);
            }
            return EventPropagation::Continue;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            // 新鲜Down结束旧尾；后续行或滚动条各自签本次资格。
            self.with_state(|s| s.ai_completion_press = Default::default());
        }
        self.with_state(refresh);
        if event.is_primary_pointer_event(PointerPhase::Click)
            && self.with_state(|s| {
                s.ai_completion_press
                    .consume_cancelled_click(self.component_id)
            })
        {
            return EventPropagation::Stop;
        }
        let active = self.read_state(|state| {
            state.ai_composer.trigger.is_some()
                && state.ai_composer.dismissed != state.ai_composer.trigger
        });
        if !active {
            self.with_state(|s| s.ai_completion_press.cancel_owned(self.component_id));
            if self.read_state(|s| s.ai_composer.drag.is_some()) {
                self.cancel_ai_completion_scroll(ctx);
            }
            return EventPropagation::Continue;
        }
        let tab = self.read_state(|s| {
            self.panel_tab_instance(s.routed_chat_editor.as_deref().unwrap_or("ai_assistant"))
        });
        let Some(tab) = tab else {
            self.with_state(|s| s.ai_completion_press.cancel_owned(self.component_id));
            return EventPropagation::Continue;
        };
        let source = ViewSource {
            owner: self.component_id,
            tab,
        };
        if self.handle_ai_completion_scroll(ctx, event) {
            return EventPropagation::Stop;
        }
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
        {
            // 补全只消费普通导航/确认；组合键保留原输入选区和宿主快捷键。
            if key.ctrl || key.meta || key.alt || (key.shift && key.key != KeyCode::Escape) {
                return EventPropagation::Continue;
            }
            if matches!(
                key.key,
                KeyCode::Escape | KeyCode::Up | KeyCode::Down | KeyCode::Enter | KeyCode::Tab
            ) {
                self.with_state(|s| s.ai_completion_press.cancel_owned(self.component_id));
            }
            match key.key {
                KeyCode::Escape => self.with_state(|state| {
                    state.ai_composer.dismissed = state.ai_composer.trigger.clone()
                }),
                KeyCode::Up | KeyCode::Down => self.with_state(|state| {
                    let count = state.ai_composer.candidates.len();
                    if count > 0 {
                        state.ai_composer.selected = if key.key == KeyCode::Up {
                            (state.ai_composer.selected + count - 1) % count
                        } else {
                            (state.ai_composer.selected + 1) % count
                        };
                    }
                }),
                KeyCode::Enter | KeyCode::Tab => {
                    if self.read_state(|state| state.ai_composer.candidates.is_empty()) {
                        self.with_state(|state| {
                            state.ai_composer.dismissed = state.ai_composer.trigger.clone()
                        });
                        return EventPropagation::Continue;
                    }
                    self.accept_ai_completion();
                }
                _ => return EventPropagation::Continue,
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if let UiEvent::Wheel(wheel) = event
            && let Some(point) = self.transform.world_point_to_local(wheel.position)
            && self.read_state(|state| state.ai_composer.popup.contains(point))
        {
            self.with_state(|state| {
                let count = state.ai_composer.candidates.len();
                let capacity = state.ai_composer.row_capacity;
                let rows = match wheel.wheel_type {
                    crate::core::WheelType::Pixel => wheel.delta_y / 44.0,
                    crate::core::WheelType::Page => wheel.delta_y * capacity as f32,
                    _ => wheel.delta_y,
                };
                state.ai_composer.scroll_row = (state.ai_composer.scroll_row as f32 - rows)
                    .round()
                    .clamp(0.0, count.saturating_sub(capacity) as f32)
                    as usize;
                state.ai_composer.selected = state.ai_composer.scroll_row;
            });
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if let Some(point) = self.transform.event_point_to_local(event) {
            let hit = self.read_state(|state| completion_index(state, point));
            if event.is_primary_pointer_event(PointerPhase::Up) {
                self.with_state(|state| state.release_completion_press(source, hit));
            }
            let accepted = event.is_primary_pointer_event(PointerPhase::Click)
                && self.with_state(|state| state.take_completion_click(source, hit));
            let popup = self.read_state(|state| state.ai_composer.popup);
            if popup.contains(point) {
                if event.is_primary_pointer_event(PointerPhase::Down) {
                    self.with_state(|state| state.begin_completion_press(source, hit));
                    ctx.request_focus(self.read_state(|state| state.ai_input.id()));
                }
                if accepted && let Some(index) = hit {
                    self.with_state(|state| state.ai_composer.selected = index);
                    self.accept_ai_completion();
                }
                ctx.set_cursor(crate::core::CursorIcon::Pointer);
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if event.is_primary_pointer_event(PointerPhase::Down) {
                self.with_state(|state| {
                    state.ai_composer.dismissed = state.ai_composer.trigger.clone()
                });
                ctx.request_redraw();
            }
        }
        EventPropagation::Continue
    }
    fn accept_ai_completion(&self) {
        self.with_state(|state| {
            let Some((start, end, _)) = state.ai_composer.trigger.clone() else {
                return;
            };
            let Some(candidate) = state.ai_composer.candidates.get(state.ai_composer.selected)
            else {
                return;
            };
            let mut text = candidate.insert_text.clone();
            if !text.ends_with(char::is_whitespace) {
                text.push(' ');
            }
            if state
                .ai_input
                .replace_grapheme_range(start, end, &text)
                .is_ok()
            {
                state.ai_completion_press.cancel_owned(self.component_id);
                state.ai_composer = Default::default();
                refresh(state);
            }
        });
    }
}

/// 原popup/行高/滚动偏移共用一次命中；不保存第二几何表。
fn completion_index(state: &EditorWorkbenchState, point: crate::Point) -> Option<usize> {
    let popup = state.ai_composer.popup;
    if !popup.contains(point) || point.y < popup.y + geometry::HEADER {
        return None;
    }
    let index = state.ai_composer.scroll_row
        + ((point.y - popup.y - geometry::HEADER) / geometry::ROW)
            .floor()
            .max(0.0) as usize;
    (index < state.ai_composer.candidates.len()).then_some(index)
}
