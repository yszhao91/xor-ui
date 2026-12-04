//! 二维点选、跨行选区与键盘导航；统一修改原光标，不另存输入正文。
use super::*;
impl Input {
    pub(in crate::data_entry::input) fn set_cursor_from_point(
        &mut self,
        x: f32,
        y: f32,
        extend: bool,
    ) {
        if self.config.input_type != InputType::Textarea {
            self.set_cursor_from_pointer(x, extend);
            return;
        }
        self.prepare_textarea_metrics();
        let view = self.textarea.viewport;
        if extend && (y < view.y || y > view.bottom()) {
            self.textarea.scroll_y = (self.textarea.scroll_y
                + if y < view.y {
                    -self.textarea.line_height
                } else {
                    self.textarea.line_height
                })
            .clamp(0.0, self.textarea.max_offset);
        }
        let next = self
            .text_display()
            .source_position(self.textarea.hit_local(x, y));
        self.set_cursor(next, extend);
    }
    pub(in crate::data_entry::input) fn handle_textarea_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if let UiEvent::Wheel(wheel) = event {
            let bounds = Rect::new(0.0, 0.0, self.size.0, self.get_actual_height());
            if self
                .transform
                .world_point_to_local(wheel.position)
                .is_some_and(|p| bounds.contains(p))
            {
                let amount = wheel.delta_y
                    * match wheel.wheel_type {
                        crate::core::WheelType::Line => self.textarea.line_height * 3.0,
                        crate::core::WheelType::Pixel => 1.0,
                        crate::core::WheelType::Page => self.textarea.viewport.height,
                    };
                self.textarea.scroll_y =
                    (self.textarea.scroll_y - amount).clamp(0.0, self.textarea.max_offset);
                self.textarea.reveal_cursor = false;
                ctx.request_redraw();
                return true;
            }
        }
        if let Some((start_y, start_offset)) = self.textarea.drag {
            if event.is_primary_pointer_event(PointerPhase::Up) {
                self.textarea.drag = None;
                ctx.release_pointer(self.component_id);
                return true;
            }
            if event.is_pointer_event(PointerPhase::Move)
                && let Some(point) = self.transform.event_point_to_local(event)
                && let Some(metrics) = self.textarea_scrollbar()
            {
                self.textarea.scroll_y = metrics.offset_after_drag(start_offset, point.y - start_y);
                self.textarea.reveal_cursor = false;
                ctx.request_redraw();
                return true;
            }
        }
        if event.is_primary_pointer_event(PointerPhase::Down)
            && let Some(point) = self.transform.event_point_to_local(event)
            && let Some(metrics) = self.textarea_scrollbar()
            && metrics.track.contains(point)
        {
            self.focused = true;
            self.state = InputState::Focus;
            ctx.request_focus(self.component_id);
            if metrics.thumb.contains(point) {
                self.textarea.drag = Some((point.y, self.textarea.scroll_y));
                ctx.capture_pointer(self.component_id);
            } else {
                self.textarea.scroll_y = (self.textarea.scroll_y
                    + if point.y < metrics.thumb.y {
                        -metrics.track.height
                    } else {
                        metrics.track.height
                    })
                .clamp(0.0, self.textarea.max_offset);
            }
            self.textarea.reveal_cursor = false;
            ctx.set_cursor(crate::core::CursorIcon::Pointer);
            ctx.request_redraw();
            return true;
        }
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && self.focused
            && !self.has_ime_preedit()
            && matches!(
                key.key,
                KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End
            )
        {
            let row = self.textarea.line_at_cursor(self.cursor_position);
            let caret = self.textarea.caret_local(self.cursor_position);
            let preferred = self.textarea.preferred_x.unwrap_or(caret.x);
            let next = match key.key {
                KeyCode::Home if key.ctrl || key.meta => 0,
                KeyCode::End if key.ctrl || key.meta => self.text_graphemes.len(),
                KeyCode::Home => self.textarea.lines[row].start,
                KeyCode::End => self.textarea.lines[row].end,
                KeyCode::Up | KeyCode::Down => {
                    let target = if key.key == KeyCode::Up {
                        row.saturating_sub(1)
                    } else {
                        (row + 1).min(self.textarea.lines.len() - 1)
                    };
                    self.textarea.hit_local(
                        preferred,
                        self.textarea.viewport.y + target as f32 * self.textarea.line_height
                            - self.textarea.scroll_y
                            + 1.0,
                    )
                }
                _ => self.cursor_position,
            };
            self.set_cursor(next, key.shift);
            if matches!(key.key, KeyCode::Up | KeyCode::Down) {
                self.textarea.preferred_x = Some(preferred);
            }
            self.prepare_textarea_metrics();
            self.update_ime_candidate_area(ctx);
            ctx.request_redraw();
            return true;
        }
        false
    }
}
