//! 原ContextMenu拥有Up开菜单的尾Click资格，不在宿主另存手势队列。
use super::*;

impl ContextMenu {
    /// 宿主沿原动作打开菜单后传本次原事件；仅Up需要保同button尾Click。
    /// 普通Click、DownClick和键盘打开保持原协议，不凭空屏蔽后续点击。
    pub fn retain_opening_release(&mut self, event: &UiEvent) {
        self.opening_release_button =
            if self.open && event.pointer_phase() == Some(PointerPhase::Up) {
                event.pointer_button()
            } else {
                None
            };
    }

    pub(super) fn consume_opening_release(&mut self, event: &UiEvent) -> bool {
        match event.pointer_phase() {
            Some(PointerPhase::Down) => self.opening_release_button = None,
            Some(PointerPhase::Click)
                if self.open
                    && self.opening_release_button.is_some()
                    && self.opening_release_button == event.pointer_button() =>
            {
                self.opening_release_button = None;
                return true;
            }
            _ => {}
        }
        false
    }
}
