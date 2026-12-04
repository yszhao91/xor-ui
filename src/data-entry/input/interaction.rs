//! Input 的指针、键盘、剪贴板与 IME 事件语义。

use super::*;

impl Input {
    pub(super) fn handle_input_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.config.disabled && !matches!(event, UiEvent::Blur(_)) {
            return EventPropagation::Continue;
        }
        if self.config.input_type == InputType::Textarea {
            self.prepare_textarea_metrics();
            if self.handle_textarea_event(ctx, event) {
                return EventPropagation::Stop;
            }
        }
        let bounds = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        let inside = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|local| bounds.contains(local));
        let clear_inside = self
            .transform
            .event_point_to_local(event)
            .zip(self.clear_button_rect())
            .is_some_and(|(local, clear)| clear.contains(local));
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                if let Some(local) = self.transform.event_point_to_local(event)
                    && self.pointer_selection_anchor.is_some()
                {
                    self.extend_pointer_selection(local);
                    ctx.set_cursor(crate::core::CursorIcon::Text);
                    self.update_ime_candidate_area(ctx);
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
                let was_hovered = self.hovered;
                self.hovered = inside;
                if self.hovered != was_hovered && !self.focused {
                    self.state = if self.hovered {
                        InputState::Hover
                    } else {
                        InputState::Normal
                    };
                    ctx.request_redraw();
                }
                if self.hovered {
                    ctx.set_cursor(if clear_inside {
                        crate::core::CursorIcon::Pointer
                    } else {
                        crate::core::CursorIcon::Text
                    });
                }
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) && clear_inside => {
                self.focused = true;
                self.state = InputState::Focus;
                ctx.request_focus(self.component_id);
                ctx.set_cursor(crate::core::CursorIcon::Pointer);
                self.update_ime_candidate_area(ctx);
                EventPropagation::Stop
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) && clear_inside => {
                self.select_all();
                self.delete_selection();
                self.ime_state = ImeState::default();
                self.pointer_selection_anchor = None;
                self.click_selection = Default::default();
                ctx.release_pointer(self.component_id);
                ctx.set_cursor(crate::core::CursorIcon::Text);
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) && inside => {
                let local = self
                    .transform
                    .event_point_to_local(event)
                    .unwrap_or_default();
                let anchor = self.cursor_position;
                if event.pointer_modifiers().shift {
                    self.click_selection = Default::default();
                    self.pointer_selection_anchor = Some(self.selection_anchor.unwrap_or(anchor));
                    self.set_cursor_from_point(local.x, local.y, true);
                } else {
                    self.set_cursor_from_point(local.x, local.y, false);
                    self.pointer_selection_anchor = Some(self.cursor_position);
                    self.begin_pointer_selection(local, false);
                }
                self.focused = true;
                self.state = InputState::Focus;
                ctx.request_focus(self.component_id);
                ctx.capture_pointer(self.component_id);
                ctx.set_cursor(crate::core::CursorIcon::Text);
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            _ if (event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_primary_pointer_event(PointerPhase::Up))
                && self.pointer_selection_anchor.is_some() =>
            {
                if let Some(local) = self.transform.event_point_to_local(event) {
                    self.extend_pointer_selection(local);
                }
                self.pointer_selection_anchor = None;
                self.click_selection
                    .finish(event.is_primary_pointer_event(PointerPhase::Click));
                ctx.release_pointer(self.component_id);
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            _ if (event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_primary_pointer_event(PointerPhase::DoubleClick))
                && inside =>
            {
                let local = self
                    .transform
                    .event_point_to_local(event)
                    .unwrap_or_default();
                if !self.click_selection.consume_release_click() {
                    self.set_cursor_from_point(local.x, local.y, event.pointer_modifiers().shift);
                    if event.pointer_modifiers().shift {
                        self.click_selection = Default::default();
                    } else {
                        self.begin_pointer_selection(
                            local,
                            event.is_primary_pointer_event(PointerPhase::DoubleClick),
                        );
                    }
                    self.pointer_selection_anchor = None;
                    self.click_selection.finish(true);
                }
                self.focused = true;
                self.state = InputState::Focus;
                ctx.request_focus(self.component_id);
                ctx.release_pointer(self.component_id);
                ctx.set_cursor(crate::core::CursorIcon::Text);
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Focus(focus) if focus.target_id == self.component_id.to_string() => {
                self.focused = true;
                self.state = InputState::Focus;
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Blur(blur) if blur.target_id == self.component_id.to_string() => {
                self.focused = false;
                self.state = InputState::Normal;
                self.ime_state = ImeState::default();
                // 弹层/窗口临时接管焦点后仍能操作原选区；正文不增加备份。
                self.history.break_group();
                self.textarea.invalidate();
                self.pointer_selection_anchor = None;
                self.click_selection = Default::default();
                self.textarea.drag = None;
                ctx.release_pointer(self.component_id);
                ctx.clear_ime_candidate_area();
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Text(text) if self.focused => {
                self.insert_text(&text.text);
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Ime(ime_event) if self.focused => {
                if self.config.read_only {
                    ctx.clear_ime_candidate_area();
                    return EventPropagation::Stop;
                }
                match ime_event {
                    ImeEvent::Enabled => {}
                    ImeEvent::Preedit(text, cursor) => {
                        self.ime_state.preedit = (!text.is_empty()).then(|| text.clone());
                        self.ime_state.cursor =
                            cursor.map(|byte_index| ime_cursor_grapheme_index(text, byte_index));
                    }
                    ImeEvent::Commit(text) => {
                        self.ime_state = ImeState::default();
                        self.insert_text(text);
                    }
                    ImeEvent::Disabled => self.ime_state = ImeState::default(),
                }
                self.textarea.invalidate();
                self.update_ime_candidate_area(ctx);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Clipboard(clipboard) if self.focused => {
                if self.config.read_only && !matches!(clipboard, ClipboardEvent::Copy) {
                    return EventPropagation::Stop;
                }
                // 密码可粘贴，但不能通过复制/剪切写出遮盖的明文。
                if self.config.input_type == InputType::Password
                    && matches!(clipboard, ClipboardEvent::Copy | ClipboardEvent::Cut)
                {
                    return EventPropagation::Stop;
                }
                match clipboard {
                    ClipboardEvent::Copy => {
                        if let Some(text) = self.selected_text() {
                            ctx.write_clipboard_text(text);
                        }
                    }
                    ClipboardEvent::Cut => {
                        if let Some(text) = self.selected_text() {
                            ctx.write_clipboard_text(text);
                            self.delete_selection();
                        }
                    }
                    ClipboardEvent::Paste(text) => self.insert_text(text),
                }
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Keyboard(keyboard)
                if self.focused && matches!(keyboard.event_type, KeyboardEventType::Down) =>
            {
                if self.handle_keyboard(ctx, keyboard) {
                    self.update_ime_candidate_area(ctx);
                    ctx.request_redraw();
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Enter) => {
                self.hovered = true;
                if !self.focused {
                    self.state = InputState::Hover;
                }
                ctx.set_cursor(crate::core::CursorIcon::Text);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                if !self.focused {
                    self.state = InputState::Normal;
                }
                ctx.request_redraw();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        }
    }

    pub(in crate::data_entry::input) fn ime_candidate_area(
        &mut self,
    ) -> crate::core::ImeCandidateArea {
        if self.config.input_type == InputType::Textarea {
            self.prepare_textarea_metrics();
        } else {
            self.prepare_single_line_cursor();
        }
        let rect = if self.cursor_world_rect.width > 0.0 && self.cursor_world_rect.height > 0.0 {
            self.cursor_world_rect
        } else {
            let (x, y) = self.transform.local_to_world(12.0, self.size.1);
            Rect::new(x, y, 1.0, self.size.1)
        };
        crate::core::ImeCandidateArea {
            position: crate::core::Point::new(rect.x, rect.y),
            size: (rect.width.max(1.0), rect.height.max(1.0)),
        }
    }
}
