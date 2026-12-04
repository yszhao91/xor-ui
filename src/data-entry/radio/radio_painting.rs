//! radio_painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Radio {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let radio_rect = self.radio_rect();

        let border_color = if self.config.disabled {
            theme.colors.border
        } else if self.config.checked {
            theme.colors.primary
        } else if self.state == RadioState::Hover {
            theme.colors.primary_hover
        } else {
            theme.colors.border
        };

        let bg_color = if self.config.disabled {
            theme.colors.bg_elevated
        } else {
            theme.colors.bg_container
        };

        ctx.fill_rounded_rect(
            radio_rect,
            radio_rect.width,
            radio_rect.height,
            RADIO_SIZE / 2.0,
            bg_color,
        );
        ctx.stroke_rounded_rect(radio_rect, RADIO_SIZE / 2.0, 1.0, border_color, None);

        if self.config.checked {
            let dot_size = 8.0;
            let dot_rect = Rect::new(
                radio_rect.x + (radio_rect.width - dot_size) / 2.0,
                radio_rect.y + (radio_rect.height - dot_size) / 2.0,
                dot_size,
                dot_size,
            );
            let dot_color = if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.primary
            };
            ctx.fill_rounded_rect(dot_rect, dot_size, dot_size, dot_size / 2.0, dot_color);
        }

        if !self.config.label.is_empty() {
            let text_color = if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };

            ctx.draw_text(
                &self.config.label,
                Point::new(RADIO_SIZE + LABEL_GAP, self.size.1 / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                FONT_SIZE,
            );
        }
    }

    pub(super) fn handle_radio_event(&mut self, event: &UiEvent) -> bool {
        if self.config.disabled {
            self.hovered = false;
            self.state = RadioState::Disabled;
            return false;
        }

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                let was_hovered = self.hovered;
                self.hovered = self.full_bounds().contains(local);
                self.state = if self.hovered {
                    RadioState::Hover
                } else {
                    RadioState::Normal
                };
                self.hovered != was_hovered || self.hovered
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.full_bounds().contains(local) {
                    self.config.checked = true;
                    self.hovered = true;
                    self.state = RadioState::Hover;
                    return true;
                }
                false
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.full_bounds().contains(local) {
                    self.hovered = true;
                    self.state = RadioState::Active;
                    return true;
                }
                false
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                self.hovered = self.full_bounds().contains(local);
                self.state = if self.hovered {
                    RadioState::Hover
                } else {
                    RadioState::Normal
                };
                self.hovered
            }
            Some(PointerPhase::Leave) => {
                self.hovered = false;
                self.state = RadioState::Normal;
                true
            }
            _ => false,
        }
    }
}
