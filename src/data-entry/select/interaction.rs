//! 原Select的interaction职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn dispatch_select_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let runtime_closed = self.synchronize_overlay(ctx);
        if self.config.disabled {
            self.close_popup(ctx);
            self.state = SelectState::Disabled;
            return false;
        }
        if runtime_closed {
            return !matches!(event, UiEvent::Keyboard(key) if key.key == KeyCode::Tab);
        }

        if let UiEvent::Wheel(wheel) = event {
            if self.popup_contains_world_point(wheel.position)
                && wheel.delta_y.is_finite()
                && wheel.delta_y.abs() > f32::EPSILON
            {
                self.scroll_popup(wheel.delta_y, wheel.wheel_type);
                ctx.request_redraw();
                return true;
            }
            return false;
        }

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                let hovered_control = self.control_bounds().contains(local);
                self.hovered_index = self.option_index_at_local_point(local);
                self.state = if self.is_open {
                    SelectState::Focus
                } else if hovered_control {
                    SelectState::Hover
                } else {
                    SelectState::Normal
                };
                hovered_control || self.hovered_index.is_some()
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.show_clear() && self.clear_rect().contains(local) {
                    self.clear_selection();
                    self.overlay.close(ctx, &mut self.is_open);
                    self.state = SelectState::Hover;
                    return true;
                }

                if self.control_bounds().contains(local) {
                    ctx.request_focus(self.component_id);
                    return self.toggle_popup(ctx);
                }

                if self.is_open {
                    if let Some(index) = self.option_index_at_local_point(local) {
                        return self.select_option(ctx, index);
                    }

                    let inside_popup_or_control = self.control_bounds().contains(local)
                        || self.dropdown_bounds().contains(local);
                    if !inside_popup_or_control {
                        self.close_popup(ctx);
                    }
                    return inside_popup_or_control;
                }

                self.close_popup(ctx);
                false
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                let inside = self.control_bounds().contains(local)
                    || (self.is_open && self.dropdown_bounds().contains(local));
                if inside {
                    ctx.request_focus(self.component_id);
                } else if self.is_open {
                    self.close_popup(ctx);
                }
                inside
            }
            Some(PointerPhase::Leave) => {
                self.hovered_index = None;
                if !self.is_open {
                    self.state = SelectState::Normal;
                }
                true
            }
            _ => match event {
                UiEvent::Keyboard(keyboard) => {
                    if !keyboard.is_down() || !ctx.has_focus(self.component_id) {
                        return false;
                    }
                    self.handle_key_code(ctx, keyboard.key, false)
                }
                event if ctx.has_focus(self.component_id) && event.committed_text().is_some() => {
                    let mut handled = false;
                    for ch in event
                        .committed_text()
                        .expect("committed text checked above")
                        .chars()
                        .filter(|ch| !ch.is_control())
                    {
                        handled = self.push_search_char(ctx, ch) || handled;
                    }
                    handled
                }
                UiEvent::Focus(focus) if focus.target_id == self.component_id.to_string() => {
                    self.state = SelectState::Focus;
                    true
                }
                UiEvent::Blur(blur) if blur.target_id == self.component_id.to_string() => {
                    self.close_popup(ctx);
                    self.state = SelectState::Normal;
                    true
                }
                UiEvent::Window(crate::core::WindowEvent::Unfocused) => self.close_popup(ctx),
                _ => false,
            },
        }
    }

    pub(super) fn handle_key_code(
        &mut self,
        ctx: &mut EventCtx,
        key: KeyCode,
        runtime_closed: bool,
    ) -> bool {
        match key {
            KeyCode::Escape => self.close_popup(ctx) || runtime_closed,
            KeyCode::Tab => {
                self.close_popup(ctx);
                false
            }
            KeyCode::Enter => {
                if !self.is_open && self.open_popup(ctx) {
                    return true;
                }

                if let Some(index) = self.hovered_index {
                    self.select_option(ctx, index)
                } else {
                    self.commit_search_as_tag()
                }
            }
            KeyCode::Down => {
                if !self.is_open {
                    self.open_popup(ctx);
                } else {
                    self.move_hover(1);
                }
                true
            }
            KeyCode::Up => {
                if self.is_open {
                    self.move_hover(-1);
                    true
                } else {
                    false
                }
            }
            KeyCode::Home | KeyCode::End if self.is_open => {
                let enabled = self
                    .filtered_option_indices()
                    .into_iter()
                    .filter(|index| !self.config.options[*index].disabled)
                    .collect::<Vec<_>>();
                self.hovered_index = if key == KeyCode::Home {
                    enabled.first()
                } else {
                    enabled.last()
                }
                .copied();
                self.ensure_hover_visible();
                true
            }
            KeyCode::Backspace => {
                if self.config.show_search && self.is_open && !self.search_text.is_empty() {
                    self.search_text.pop();
                    self.popup_scroll_row = 0;
                    self.hovered_index = self.first_enabled_visible_index();
                    true
                } else {
                    false
                }
            }
            KeyCode::Delete => {
                if self.config.allow_clear && !self.selected_indices.is_empty() {
                    self.clear_selection();
                    true
                } else {
                    false
                }
            }
            KeyCode::Space => self.push_search_char(ctx, ' '),
            _ => {
                if let Some(ch) = key_code_to_char(key) {
                    self.push_search_char(ctx, ch)
                } else {
                    false
                }
            }
        }
    }

    pub(super) fn push_search_char(&mut self, ctx: &mut EventCtx, ch: char) -> bool {
        if !self.config.show_search {
            return false;
        }
        if !self.is_open {
            self.open_popup(ctx);
        }
        self.search_text.push(ch);
        self.popup_scroll_row = 0;
        self.hovered_index = self.first_enabled_visible_index();
        true
    }
}

fn key_code_to_char(key: KeyCode) -> Option<char> {
    match key {
        KeyCode::A => Some('a'),
        KeyCode::B => Some('b'),
        KeyCode::C => Some('c'),
        KeyCode::D => Some('d'),
        KeyCode::E => Some('e'),
        KeyCode::F => Some('f'),
        KeyCode::G => Some('g'),
        KeyCode::H => Some('h'),
        KeyCode::I => Some('i'),
        KeyCode::J => Some('j'),
        KeyCode::K => Some('k'),
        KeyCode::L => Some('l'),
        KeyCode::M => Some('m'),
        KeyCode::N => Some('n'),
        KeyCode::O => Some('o'),
        KeyCode::P => Some('p'),
        KeyCode::Q => Some('q'),
        KeyCode::R => Some('r'),
        KeyCode::S => Some('s'),
        KeyCode::T => Some('t'),
        KeyCode::U => Some('u'),
        KeyCode::V => Some('v'),
        KeyCode::W => Some('w'),
        KeyCode::X => Some('x'),
        KeyCode::Y => Some('y'),
        KeyCode::Z => Some('z'),
        KeyCode::Key0 => Some('0'),
        KeyCode::Key1 => Some('1'),
        KeyCode::Key2 => Some('2'),
        KeyCode::Key3 => Some('3'),
        KeyCode::Key4 => Some('4'),
        KeyCode::Key5 => Some('5'),
        KeyCode::Key6 => Some('6'),
        KeyCode::Key7 => Some('7'),
        KeyCode::Key8 => Some('8'),
        KeyCode::Key9 => Some('9'),
        _ => None,
    }
}
