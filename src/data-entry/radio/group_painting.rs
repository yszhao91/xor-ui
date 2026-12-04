//! group_painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl RadioGroup {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        for (index, rect) in self.option_rects().into_iter().enumerate() {
            let Some(option) = self.options.get(index) else {
                continue;
            };
            let is_checked = option.value == self.value;
            let is_disabled = self.disabled || option.disabled;

            match self.option_type {
                RadioGroupOptionType::Default => {
                    let mut radio = Radio::new(
                        RadioConfig::new()
                            .label(option.label.clone())
                            .checked(is_checked)
                            .disabled(is_disabled),
                    )
                    .position(rect.x, rect.y);
                    if self.hovered_index == Some(index) {
                        radio.hovered = true;
                        radio.state = RadioState::Hover;
                    }
                    if self.pressed_index == Some(index) {
                        radio.state = RadioState::Active;
                    }
                    Component::render(&mut radio, ctx);
                }
                RadioGroupOptionType::Button => {
                    let mut button = RadioButton::new(
                        RadioConfig::new()
                            .label(option.label.clone())
                            .checked(is_checked)
                            .disabled(is_disabled),
                    )
                    .button_style(self.button_style)
                    .position(rect.x, rect.y)
                    .size(rect.width, rect.height);
                    if self.hovered_index == Some(index) {
                        button.hovered = true;
                        button.state = RadioState::Hover;
                    }
                    if self.pressed_index == Some(index) {
                        button.state = RadioState::Active;
                    }
                    Component::render(&mut button, ctx);
                }
            }
        }
    }

    pub(super) fn handle_group_event(&mut self, event: &UiEvent) -> bool {
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                self.hovered_index = self.option_index_at_event_point(event);
                self.hovered_index.is_some()
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                self.pressed_index = self.option_index_at_event_point(event);
                self.pressed_index.is_some()
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                let released_index = self.option_index_at_event_point(event);
                let handled = self.pressed_index.is_some() && self.pressed_index == released_index;
                self.pressed_index = None;
                handled
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(index) = self.option_index_at_event_point(event) {
                    self.value = self.options[index].value.clone();
                    self.hovered_index = Some(index);
                    true
                } else {
                    false
                }
            }
            Some(PointerPhase::Leave) => {
                self.hovered_index = None;
                self.pressed_index = None;
                true
            }
            _ => false,
        }
    }
}
