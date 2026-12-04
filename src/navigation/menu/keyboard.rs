//! 主菜单键盘焦点沿现有父路径导航，跳过分隔和禁用项。
use super::*;

impl Menu {
    pub(super) fn items_at_depth(&self, depth: usize) -> &[MenuItem] {
        let Some(root) = self
            .items
            .iter()
            .find(|item| Some(item.key.as_str()) == self.open_key.as_deref())
        else {
            return &[];
        };
        let mut items = root.children.as_slice();
        for key in self.open_path.iter().take(depth) {
            let Some(item) = items.iter().find(|item| item.key == *key) else {
                return &[];
            };
            items = &item.children;
        }
        items
    }

    fn move_selection(&mut self, direction: i32, edge: Option<bool>) {
        let items = self.items_at_depth(self.focused_panel);
        let keys = items
            .iter()
            .filter(|item| !item.disabled && !item.separator)
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        if keys.is_empty() {
            return;
        }
        let index = match edge {
            Some(false) => 0,
            Some(true) => keys.len() - 1,
            None => self
                .hovered_key
                .as_ref()
                .and_then(|key| keys.iter().position(|k| k == key))
                .map_or(if direction < 0 { keys.len() - 1 } else { 0 }, |i| {
                    (i as i32 + direction).rem_euclid(keys.len() as i32) as usize
                }),
        };
        self.hovered_key = Some(keys[index].clone());
        self.open_path.truncate(self.focused_panel);
        self.scroll_offsets.truncate(self.focused_panel + 1);
        self.ensure_selection_visible();
    }

    fn switch_root(&mut self, direction: i32) {
        let keys = self
            .items
            .iter()
            .filter(|item| !item.disabled && !item.separator && !item.children.is_empty())
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        if keys.is_empty() {
            return;
        }
        let index = keys
            .iter()
            .position(|key| Some(key.as_str()) == self.open_key.as_deref())
            .unwrap_or(0);
        self.set_open_key(Some(
            keys[(index as i32 + direction).rem_euclid(keys.len() as i32) as usize].clone(),
        ));
        self.hovered_key = None;
        self.move_selection(1, Some(false));
    }

    fn enter_selection(&mut self, ctx: &mut EventCtx, activate: bool) {
        if self.hovered_key.is_none() {
            self.move_selection(1, Some(false));
        }
        let Some(item) = self.items_at_depth(self.focused_panel).iter().find(|item| {
            Some(item.key.as_str()) == self.hovered_key.as_deref()
                && !item.disabled
                && !item.separator
        }) else {
            return;
        };
        let key = item.key.clone();
        let branch = !item.children.is_empty();
        if branch {
            self.open_path.truncate(self.focused_panel);
            self.open_path.push(key);
            self.focused_panel += 1;
            self.hovered_key = None;
            self.move_selection(1, Some(false));
            self.open_menu_overlay(ctx);
        } else if activate {
            self.clicked_key = Some(command_key(
                self.open_key.as_deref().unwrap_or_default(),
                &self.open_path[..self.focused_panel.min(self.open_path.len())],
                &key,
            ));
            self.close_open_menu(ctx);
        } else if self.config.mode == MenuMode::Horizontal {
            self.switch_root(1);
            self.open_menu_overlay(ctx);
        }
    }

    pub(super) fn handle_menu_key(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> Option<EventPropagation> {
        if self.config.mode == MenuMode::Horizontal && event.is_key_down(KeyCode::F10) {
            if self.open_key.is_some() {
                self.close_open_menu(ctx);
            } else if let Some(item) = self
                .items
                .iter()
                .find(|item| !item.disabled && !item.separator && !item.children.is_empty())
            {
                self.set_open_key(Some(item.key.clone()));
                self.move_selection(1, Some(false));
                self.open_menu_overlay(ctx);
            }
            ctx.request_redraw();
            return Some(EventPropagation::Stop);
        }
        self.open_key.as_ref()?;
        if event.is_key_down(KeyCode::Tab) {
            self.close_open_menu(ctx);
            return Some(EventPropagation::Continue);
        }
        if event.is_key_down(KeyCode::Escape) {
            self.close_open_menu(ctx);
        } else if event.is_key_down(KeyCode::Down) {
            self.move_selection(1, None);
        } else if event.is_key_down(KeyCode::Up) {
            self.move_selection(-1, None);
        } else if event.is_key_down(KeyCode::Home) {
            self.move_selection(1, Some(false));
        } else if event.is_key_down(KeyCode::End) {
            self.move_selection(-1, Some(true));
        } else if event.is_key_down(KeyCode::Right) {
            self.enter_selection(ctx, false);
        } else if event.is_key_down(KeyCode::Left) {
            if self.focused_panel > 0 {
                let parent = self.open_path.get(self.focused_panel - 1).cloned();
                self.focused_panel -= 1;
                self.open_path.truncate(self.focused_panel);
                self.scroll_offsets.truncate(self.focused_panel + 1);
                self.hovered_key = parent;
            } else if self.config.mode == MenuMode::Horizontal {
                self.switch_root(-1);
            }
            self.open_menu_overlay(ctx);
        } else if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) {
            // 同一次长按进入子菜单后，repeat 不能替代新的叶命令确认。
            if matches!(event, UiEvent::Keyboard(key) if key.repeat) {
                return Some(EventPropagation::Stop);
            }
            self.enter_selection(ctx, true);
        } else {
            return None;
        }
        ctx.request_redraw();
        Some(EventPropagation::Stop)
    }
}
