//! interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Checkbox {
    pub(super) fn handle_checkbox_event(&mut self, event: &UiEvent) -> bool {
        if self.config.disabled {
            self.hovered = false;
            self.state = CheckboxState::Disabled;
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
                    CheckboxState::Hover
                } else {
                    CheckboxState::Normal
                };
                self.hovered != was_hovered || self.hovered
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.full_bounds().contains(local) {
                    self.toggle();
                    self.state = CheckboxState::Hover;
                    self.hovered = true;
                    return true;
                }
                false
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return false;
                };
                if self.full_bounds().contains(local) {
                    self.state = CheckboxState::Active;
                    self.hovered = true;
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
                    CheckboxState::Hover
                } else {
                    CheckboxState::Normal
                };
                self.hovered
            }
            Some(PointerPhase::Leave) => {
                self.hovered = false;
                self.state = CheckboxState::Normal;
                true
            }
            _ => false,
        }
    }
}
