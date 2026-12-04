//! 目录键盘导航复用Tree选区；Explorer展开与资源页逐级进入保持各自语义。
use super::*;
use crate::core::EventCtx;
#[cfg(test)]
#[path = "shortcut_qualification_tests.rs"]
mod shortcut_qualification_tests;
#[path = "tree_navigation.rs"]
mod tree_navigation;
#[cfg(test)]
#[path = "tree_navigation_tests.rs"]
mod tree_navigation_tests;

impl EditorWorkbench {
    pub(super) fn dispatch_project_browser_keyboard(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if key.event_type != KeyboardEventType::Down || key.alt || !ctx.has_focus(self.component_id)
        {
            return false;
        }
        let Some(focus) = self.read_state(|s| s.project_browser.focus.clone()) else {
            return false;
        };
        // 文件Redo尚无事务历史；不能恢复删除，也不能回退到CAD/场景历史。
        if (key.ctrl || key.meta) && (key.key == KeyCode::Y || (key.key == KeyCode::Z && key.shift))
        {
            return true;
        }
        let command = match (key.key, key.ctrl || key.meta, key.shift) {
            (KeyCode::F2, false, _) => Some("project/rename"),
            (KeyCode::Delete, false, _) => Some("project/delete"),
            (KeyCode::F5, false, _) => Some("project/refresh"),
            (KeyCode::C, true, _) => Some("project/copy"),
            (KeyCode::X, true, _) => Some("project/cut"),
            (KeyCode::V, true, _) => Some("project/paste"),
            (KeyCode::Z, true, false) => Some("project/restore"),
            (KeyCode::N, true, false) => Some("project/new_file"),
            (KeyCode::N, true, true) => Some("project/new_folder"),
            _ => None,
        };
        if let Some(command) = command {
            // 删除是一份文件意图；系统长按重复必须消费，不能重排文件请求或落到领域删除。
            if command == "project/delete" && key.repeat {
                return true;
            }
            self.apply_project_file_ui(ctx, command);
            ctx.request_redraw();
            return true;
        }
        if key.ctrl || key.meta {
            return false;
        }
        if focus == "explorer" && self.navigate_explorer_branch(key.key) {
            ctx.request_redraw();
            return true;
        }
        if focus == "project" && self.navigate_resource_grid(key.key) {
            ctx.request_redraw();
            return true;
        }
        if matches!(
            key.key,
            KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End
        ) {
            self.with_state(|s| {
                let b = &mut s.project_browser;
                let keys = tree::visible_keys(b, focus == "explorer");
                if keys.is_empty() {
                    return;
                }
                let previous = b
                    .selected
                    .as_ref()
                    .and_then(|key| keys.iter().position(|k| k == key));
                let index = match key.key {
                    KeyCode::Home => 0,
                    KeyCode::End => keys.len() - 1,
                    KeyCode::Up => previous.unwrap_or(0).saturating_sub(1),
                    _ => previous.map_or(0, |i| (i + 1).min(keys.len() - 1)),
                };
                let selected = keys[index].clone();
                b.selected = Some(selected.clone());
                let tree = if focus == "explorer" {
                    &mut b.explorer
                } else {
                    &mut b.resources
                };
                tree.set_selected_keys([selected]);
                let visible = (tree.size.1 / 22.0).floor().max(1.0) as usize;
                let first = tree.current_scroll_row();
                if index < first {
                    tree.set_scroll_row(index);
                } else if index >= first + visible {
                    tree.set_scroll_row(index + 1 - visible);
                }
            });
        } else if key.key == KeyCode::Enter {
            self.with_state(|s| {
                let b = &mut s.project_browser;
                let Some(path) = b.selected.clone() else {
                    return;
                };
                if focus == "explorer" && tree::entry(b, &path).is_some_and(|e| e.directory) {
                    let mut expanded = b.explorer.get_expanded_keys();
                    let expand = !expanded.contains(&path);
                    expanded.retain(|k| k != &path);
                    if expand {
                        expanded.push(path.clone());
                        if !b.pages.contains_key(&path) && !b.loading.contains(&path) {
                            s.host_commands.push(b.request(&path, 0));
                        }
                    }
                    b.explorer.set_expanded_keys(expanded);
                } else {
                    s.host_commands
                        .push(super::events::open_command(b, &path, focus == "project"));
                }
            });
        } else {
            return false;
        }
        ctx.request_redraw();
        true
    }
}
