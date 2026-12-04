//! button_painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl RadioButton {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.full_bounds();

        let bg_color = if self.config.disabled {
            theme.colors.bg_elevated
        } else if self.config.checked && matches!(self.button_style, RadioButtonStyle::Solid) {
            theme.colors.primary
        } else if self.state == RadioState::Hover {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };

        let border_color = if self.config.disabled {
            theme.colors.border
        } else if self.config.checked || self.state == RadioState::Hover {
            theme.colors.primary
        } else {
            theme.colors.border
        };

        let text_color = if self.config.disabled {
            theme.colors.text_disabled
        } else if self.config.checked && matches!(self.button_style, RadioButtonStyle::Solid) {
            [1.0, 1.0, 1.0, 1.0]
        } else if self.config.checked {
            theme.colors.primary
        } else {
            theme.colors.text_primary
        };

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            theme.border_radius.sm,
            bg_color,
        );
        ctx.stroke_rounded_rect(bounds, theme.border_radius.sm, 1.0, border_color, None);
        ctx.draw_text(
            &self.config.label,
            Point::new(bounds.width / 2.0, bounds.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            text_color,
            FONT_SIZE,
        );
    }

    pub(super) fn handle_radio_button_event(&mut self, event: &UiEvent) -> bool {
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
                    true
                } else {
                    false
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.full_bounds().contains(local) {
                    self.hovered = true;
                    self.state = RadioState::Active;
                    true
                } else {
                    false
                }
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
