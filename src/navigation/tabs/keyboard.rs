//! 键盘只操作当前焦点所在的标签组，方向随主轴切换，组合键留给宿主。
use super::*;
use crate::{EventCtx, KeyCode};

impl Tabs {
    pub(super) fn handle_navigation(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> Option<EventPropagation> {
        match event {
            UiEvent::Focus(f) if f.target_id == self.id.to_string() => {
                self.focused = true;
                self.reveal_active = true;
                if self.get_active_tab().is_none_or(|tab| tab.disabled)
                    && let Some(first) = self.tabs.iter().find(|tab| !tab.disabled)
                {
                    self.set_active_key(first.key.clone());
                }
            }
            UiEvent::Blur(f) if f.target_id == self.id.to_string() => self.focused = false,
            UiEvent::Keyboard(key)
                if ctx.has_focus(self.id)
                    && key.is_down()
                    && !(key.ctrl || key.alt || key.meta || key.shift) =>
            {
                let index = self
                    .tabs
                    .iter()
                    .position(|t| t.key == self.config.active_key);
                let vertical = self.vertical();
                let next = match key.key {
                    KeyCode::Home => self.tabs.iter().find(|t| !t.disabled),
                    KeyCode::End => self.tabs.iter().rev().find(|t| !t.disabled),
                    KeyCode::Left | KeyCode::Right if vertical => return None,
                    KeyCode::Up | KeyCode::Down if !vertical => return None,
                    KeyCode::Left | KeyCode::Up => {
                        let (before, after) = self.tabs.split_at(index.unwrap_or(0));
                        after.iter().chain(before).rev().find(|t| !t.disabled)
                    }
                    KeyCode::Right | KeyCode::Down => {
                        let (before, after) = self.tabs.split_at(index.map_or(0, |i| i + 1));
                        after.iter().chain(before).find(|t| !t.disabled)
                    }
                    _ => return None,
                }?;
                self.set_active_key(next.key.clone());
            }
            _ => return None,
        }
        ctx.request_redraw();
        Some(EventPropagation::Stop)
    }
}
