//! interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Modal {
    /// 处理鼠标移动事件
    pub(super) fn handle_mouse_move(&mut self, x: f32, y: f32) {
        if !self.open {
            self.clear_interaction_state();
            return;
        }

        let point = Point::new(x, y);
        self.hover_ok = self.ok_button_rect.is_some_and(|r| r.contains(point));
        self.hover_cancel = self.cancel_button_rect.is_some_and(|r| r.contains(point));
        self.hover_close = self.close_button_rect.is_some_and(|r| r.contains(point));
        self.hover_mask = self.mask_rect.is_some_and(|r| {
            r.contains(point) && !self.modal_rect.is_some_and(|m| m.contains(point))
        });
        self.hover_custom_buttons = self
            .custom_button_rects
            .iter()
            .map(|rect| rect.contains(point))
            .collect();
    }

    /// 处理鼠标点击事件
    pub(super) fn handle_mouse_click(&mut self, x: f32, y: f32) -> ModalAction {
        if !self.open {
            return ModalAction::None;
        }

        let point = Point::new(x, y);

        if let Some(action) = self.handle_custom_button_click(point) {
            return action;
        }

        if let Some(rect) = self.ok_button_rect
            && rect.contains(point)
            && !self.config.confirm_loading
        {
            return ModalAction::Ok;
        }

        if let Some(rect) = self.cancel_button_rect
            && rect.contains(point)
        {
            return ModalAction::Cancel;
        }

        if let Some(rect) = self.close_button_rect
            && rect.contains(point)
            && self.config.closable
        {
            return ModalAction::Close;
        }

        ModalAction::None
    }

    /// 处理键盘事件
    pub(super) fn handle_keyboard(&mut self, key: KeyCode) -> ModalAction {
        if !self.open {
            return ModalAction::None;
        }

        if key == KeyCode::Enter {
            return self.handle_enter();
        }
        ModalAction::None
    }

    pub(super) fn clear_interaction_state(&mut self) {
        self.hover_ok = false;
        self.hover_cancel = false;
        self.hover_close = false;
        self.hover_mask = false;
        self.hover_custom_buttons.clear();
    }

    pub(super) fn handle_enter(&self) -> ModalAction {
        match &self.config.footer {
            Some(ModalFooter::Default) => {
                if self.config.confirm_loading {
                    ModalAction::None
                } else {
                    ModalAction::Ok
                }
            }
            Some(ModalFooter::Custom(buttons)) if buttons.len() == 1 => {
                let button = &buttons[0];
                if button.disabled || button.loading {
                    ModalAction::None
                } else {
                    ModalAction::Ok
                }
            }
            _ => ModalAction::None,
        }
    }

    pub(super) fn handle_custom_button_click(&self, point: Point) -> Option<ModalAction> {
        let buttons = match &self.config.footer {
            Some(ModalFooter::Custom(buttons)) => buttons,
            _ => return None,
        };

        for (index, rect) in self.custom_button_rects.iter().enumerate() {
            if !rect.contains(point) {
                continue;
            }

            let Some(button) = buttons.get(index) else {
                return Some(ModalAction::None);
            };

            if button.disabled || button.loading {
                return Some(ModalAction::None);
            }

            return Some(if buttons.len() == 1 && index == 0 {
                ModalAction::Ok
            } else {
                ModalAction::Custom(index)
            });
        }

        None
    }
}
