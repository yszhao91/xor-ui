//! 终端输入走 PTY 字节协议；剪贴板和 IME 仍由原 UiRuntime/宿主处理。
use super::*;
use crate::core::{ClipboardEvent, ImeCandidateArea, ImeEvent, KeyCode, Point, PointerPhase};
impl TerminalView {
    fn cell_at(&self, point: Point) -> (u16, u16) {
        let (rows, cols) = self.handle.size();
        (
            ((point.y - 4.0) / TERMINAL_LINE_HEIGHT)
                .floor()
                .clamp(0.0, (rows - 1) as f32) as u16,
            ((point.x - 8.0) / TERMINAL_CELL_WIDTH)
                .floor()
                .clamp(0.0, (cols - 1) as f32) as u16,
        )
    }
    fn write(&mut self, ctx: &mut EventCtx, bytes: Vec<u8>) {
        self.selection = None;
        self.handle.lock().screen_mut().set_scrollback(0);
        if let Err(error) = self.handle.send_input(bytes) {
            self.handle.lock().status = error;
        }
        ctx.request_redraw();
    }
    pub(super) fn handle_terminal_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let local = self.transform.event_point_to_local(event);
        let inside = local.is_some_and(|point| self.local_bounds().contains(point));
        if event.is_primary_pointer_event(PointerPhase::Down) && inside {
            let cell = self.cell_at(local.unwrap());
            let handle = self.handle.clone();
            let buffer = handle.lock();
            self.selection = TerminalSelection::cells(&buffer, cell, cell);
            self.selecting = true;
            ctx.request_focus(self.id);
            ctx.capture_pointer(self.id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if self.selecting
            && let Some(point) = local
        {
            if event.is_pointer_event(PointerPhase::Move) {
                let end = self.cell_at(point);
                if let Some(TerminalSelection::Cells { start, .. }) = self.selection.as_ref() {
                    let start = *start;
                    let handle = self.handle.clone();
                    let buffer = handle.lock();
                    if !self.revoke_stale_cells(&buffer) {
                        self.selection = TerminalSelection::cells(&buffer, start, end);
                    }
                }
                if self.selection.is_none() {
                    self.cancel_pointer_interaction(ctx);
                }
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
            {
                self.selecting = false;
                ctx.release_pointer(self.id);
                return EventPropagation::Stop;
            }
        }
        if let UiEvent::Wheel(wheel) = event
            && inside
        {
            let mut buffer = self.handle.lock();
            let old = buffer.parser.screen().scrollback();
            let rows = if wheel.delta_y > 0.0 {
                old.saturating_add(3)
            } else {
                old.saturating_sub(3)
            };
            buffer.screen_mut().set_scrollback(rows);
            self.selection = None;
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if !ctx.has_focus(self.id) {
            return EventPropagation::Continue;
        }
        let (row, col) = self.handle.lock().parser.screen().cursor_position();
        let (x, y) = self.transform.local_to_world(
            8.0 + col as f32 * TERMINAL_CELL_WIDTH,
            4.0 + row as f32 * TERMINAL_LINE_HEIGHT,
        );
        ctx.set_ime_candidate_area(ImeCandidateArea {
            position: Point::new(x, y),
            size: (TERMINAL_CELL_WIDTH, TERMINAL_LINE_HEIGHT),
        });
        match event {
            UiEvent::Edit(command) => match command {
                crate::core::EditCommand::Copy => self.copy_selected_text(ctx),
                crate::core::EditCommand::SelectAll => self.select_all_text(ctx),
                crate::core::EditCommand::Paste if self.handle.connection_status().0 => {
                    ctx.request_clipboard_text()
                }
                _ => {}
            },
            UiEvent::Clipboard(ClipboardEvent::Copy) => self.copy_selected_text(ctx),
            UiEvent::Clipboard(ClipboardEvent::Cut) => {}
            UiEvent::Text(text) => self.write(ctx, text.text.as_bytes().to_vec()),
            UiEvent::Ime(ImeEvent::Commit(text)) => self.write(ctx, text.as_bytes().to_vec()),
            UiEvent::Ime(_) => {}
            UiEvent::Clipboard(ClipboardEvent::Paste(text)) => {
                let text = text.replace("\r\n", "\n").replace('\n', "\r");
                let data = if self.handle.lock().parser.screen().bracketed_paste() {
                    format!("\x1b[200~{text}\x1b[201~").into_bytes()
                } else {
                    text.into_bytes()
                };
                self.write(ctx, data);
            }
            UiEvent::Keyboard(key) if key.is_down() => {
                if (key.ctrl || key.meta) && key.key == KeyCode::C {
                    if let Some(text) = self.selected_text() {
                        ctx.write_clipboard_text(text);
                    } else if !key.shift {
                        self.write(ctx, vec![3]);
                    }
                } else if (key.ctrl || key.meta) && key.key == KeyCode::V {
                    ctx.request_clipboard_text();
                } else if key.shift && matches!(key.key, KeyCode::PageUp | KeyCode::PageDown) {
                    let changed = {
                        let mut buffer = self.handle.lock();
                        let screen = buffer.screen_mut();
                        let previous = screen.scrollback();
                        let rows = screen.size().0 as usize;
                        let offset = if key.key == KeyCode::PageUp {
                            previous.saturating_add(rows)
                        } else {
                            previous.saturating_sub(rows)
                        };
                        screen.set_scrollback(offset);
                        screen.scrollback() != previous
                    };
                    // Cells引用当前可见行；实际换页后撤旧坐标，All仍属于整个原缓冲。
                    if changed && matches!(self.selection, Some(TerminalSelection::Cells { .. })) {
                        self.selection = None;
                        self.cancel_pointer_interaction(ctx);
                    }
                    ctx.request_redraw();
                } else {
                    let application = self.handle.lock().parser.screen().application_cursor();
                    if let Some(bytes) = key_bytes(key, application) {
                        self.write(ctx, bytes);
                    }
                }
            }
            _ => return EventPropagation::Continue,
        }
        EventPropagation::Stop
    }
}
fn key_bytes(key: &crate::KeyboardEvent, application: bool) -> Option<Vec<u8>> {
    if key.ctrl && key.key.name().len() == 1 {
        let byte = key.key.name().as_bytes()[0];
        if byte.is_ascii_uppercase() {
            return Some(vec![byte - b'A' + 1]);
        }
    }
    let seq = match key.key {
        KeyCode::Enter => "\r",
        KeyCode::Space => " ",
        KeyCode::Tab if key.shift => "\x1b[Z",
        KeyCode::Tab => "\t",
        KeyCode::Backspace => "\x7f",
        KeyCode::Escape => "\x1b",
        KeyCode::Delete => "\x1b[3~",
        KeyCode::Up if application => "\x1bOA",
        KeyCode::Down if application => "\x1bOB",
        KeyCode::Right if application => "\x1bOC",
        KeyCode::Left if application => "\x1bOD",
        KeyCode::Up => "\x1b[A",
        KeyCode::Down => "\x1b[B",
        KeyCode::Right => "\x1b[C",
        KeyCode::Left => "\x1b[D",
        KeyCode::Home => "\x1b[H",
        KeyCode::End => "\x1b[F",
        KeyCode::PageUp => "\x1b[5~",
        KeyCode::PageDown => "\x1b[6~",
        _ => return None,
    };
    Some(seq.as_bytes().to_vec())
}
