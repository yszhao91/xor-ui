//! 顶部编辑菜单只投影 Runtime 原焦点；执行仍走原工作台/面板/控件事件管线。
use super::super::super::*;
use super::source::MenuEditState;
use crate::core::{EditCommand, EventCtx};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn project_edit_items_for_focus(
        &mut self,
        items: &mut [MenuItem],
        focused: Option<crate::ComponentId>,
    ) {
        let text = self.edit_state_for_focus(focused);
        let states = if text.is_some() {
            Vec::new()
        } else {
            self.read_state(|s| s.menu_item_states().cloned().collect::<Vec<_>>())
        };
        project(items, "", text, &states);
    }

    pub(in crate::editor::workbench) fn apply_focused_text_edit(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
    ) -> bool {
        let Some(command) = EditCommand::from_key(key) else {
            return false;
        };
        let state = ctx
            .focused()
            .and_then(|id| crate::core::editing::state_for_target(self, id));
        if let Some(state) = state {
            if state.enabled(command) {
                Component::handle_event(self, ctx, &UiEvent::Edit(command));
            }
            return true;
        }
        // 无文字所有者时保留原 CAD/场景命令；不能吞掉已有几何复制和粘贴。
        false
    }

    pub(super) fn project_text_edit_menu_state(&mut self) {
        let states = if self.menu_edit_state.is_some() {
            Vec::new()
        } else {
            self.read_state(|s| s.menu_item_states().cloned().collect::<Vec<_>>())
        };
        project(&mut self.menu.items, "", self.menu_edit_state, &states);
    }
}

fn project(
    items: &mut [MenuItem],
    parent: &str,
    text: Option<MenuEditState>,
    states: &[EditorMenuItemState],
) {
    for item in items {
        if item.separator {
            continue;
        }
        let key = if parent.is_empty() || item.key.contains('/') {
            item.key.clone()
        } else {
            format!("{parent}/{}", item.key)
        };
        if key == "edit/duplicate" {
            item.disabled = text.is_some()
                || states
                    .iter()
                    .find(|state| state.command == key)
                    .is_some_and(|state| state.disabled);
        }
        if key.starts_with("edit/")
            && let Some(command) = EditCommand::from_key(&key)
        {
            item.disabled = text.map_or_else(
                || {
                    states.iter().find(|s| s.command == key).map_or_else(
                        || {
                            matches!(
                                command,
                                EditCommand::Cut
                                    | EditCommand::Copy
                                    | EditCommand::Paste
                                    | EditCommand::SelectAll
                            )
                        },
                        |state| state.disabled,
                    )
                },
                |state| !state.enabled(command),
            );
        }
        project(&mut item.children, &key, text, states);
    }
}

#[cfg(test)]
#[path = "editing/domain_tests.rs"]
mod domain_tests;
#[cfg(test)]
#[path = "editing/inline_tests.rs"]
mod inline_tests;
#[cfg(test)]
#[path = "editing/tests.rs"]
mod tests;
