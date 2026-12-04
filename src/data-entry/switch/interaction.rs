//! interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Switch {
    pub(super) fn handle_pointer_event(&mut self, event: &UiEvent) -> bool {
        if self.config.disabled || self.config.loading {
            self.state = InteractionState::Normal;
            return false;
        }

        if event.is_pointer_event(PointerPhase::Leave) {
            let was_interacting = self.state != InteractionState::Normal;
            self.state = InteractionState::Normal;
            return was_interacting;
        }

        let Some(point) = self.transform.event_point_to_local(event) else {
            return false;
        };
        let inside = self.local_bounds().contains(point);

        if event.is_pointer_event(PointerPhase::Move) {
            if inside {
                // 宿主可在松开前补发当前位置；移动不能抹掉本次按压身份。
                if self.state != InteractionState::Active {
                    self.state = InteractionState::Hover;
                }
                true
            } else {
                if self.state == InteractionState::Hover {
                    self.state = InteractionState::Normal;
                }
                false
            }
        } else if event.is_primary_pointer_event(PointerPhase::Down) {
            if inside {
                self.state = InteractionState::Active;
                true
            } else {
                false
            }
        } else if event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
        {
            if inside && self.state == InteractionState::Active {
                self.toggle();
                self.state = InteractionState::Hover;
                true
            } else {
                self.state = InteractionState::Normal;
                false
            }
        } else {
            false
        }
    }
}
