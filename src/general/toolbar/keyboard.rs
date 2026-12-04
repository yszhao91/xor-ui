//! 单个原工具栏一个Runtime焦点，方向键只移动本工具栏的可用动作。
use super::*;
use crate::{EventCtx, KeyCode};

impl Toolbar {
    pub(super) fn handle_keyboard(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if let UiEvent::Focus(focus) = event
            && focus.target_id == self.focus_id.to_string()
        {
            self.has_focus = true;
            if self.focused_key.is_none() {
                self.focused_key = self
                    .items
                    .iter()
                    .find(|item| !item.disabled && self.supports_action(item))
                    .map(|item| item.key.clone());
            }
            // 读原Runtime同栈来源，不依赖可能已由宿主消费的clicked_key。
            let allow_tooltips =
                self.pressed_key.is_none() && !ctx.is_runtime_pointer_focus_lifecycle(event);
            self.keyboard_hint = allow_tooltips;
            self.tooltips_allowed = allow_tooltips;
            return false;
        }
        if let UiEvent::Blur(blur) = event
            && blur.target_id == self.focus_id.to_string()
        {
            self.has_focus = false;
            self.keyboard_hint = false;
            self.tooltips_allowed = false;
            return false;
        }
        if !self.config.keyboard_navigation || !ctx.has_focus(self.focus_id) {
            return false;
        }
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if !key.is_down() || key.ctrl || key.meta || key.alt {
            return false;
        }
        if key.key == KeyCode::Escape {
            self.tooltips_allowed = false;
            self.cancel_pending_activation();
            ctx.request_redraw();
            return true;
        }
        if matches!(key.key, KeyCode::Enter | KeyCode::Space) {
            if !key.repeat
                && let Some(key) = self.focused_key.clone()
            {
                self.activate_key(key);
            }
            return true;
        }
        let backwards = matches!(key.key, KeyCode::Left | KeyCode::Up);
        let forwards = matches!(key.key, KeyCode::Right | KeyCode::Down);
        if !backwards && !forwards && !matches!(key.key, KeyCode::Home | KeyCode::End) {
            return false;
        }
        let keys = self
            .items
            .iter()
            .filter(|item| !item.disabled && self.supports_action(item))
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        if keys.is_empty() {
            return true;
        }
        let current = self
            .focused_key
            .as_ref()
            .and_then(|key| keys.iter().position(|value| value == key));
        let index = match key.key {
            KeyCode::Home => 0,
            KeyCode::End => keys.len() - 1,
            _ if backwards => current.unwrap_or(1).saturating_sub(1),
            _ => current.map_or(0, |index| (index + 1).min(keys.len() - 1)),
        };
        self.focused_key = Some(keys[index].clone());
        self.has_focus = true;
        self.keyboard_hint = self.pressed_key.is_none();
        self.tooltips_allowed = self.pressed_key.is_none();
        ctx.request_redraw();
        true
    }
}
