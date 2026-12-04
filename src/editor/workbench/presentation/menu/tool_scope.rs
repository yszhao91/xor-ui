//! Ribbon和Shelf共用原菜单的只读范围投影；不持有另一份菜单目录或选区状态。
use super::*;
use std::borrow::Cow;

impl EditorWorkbench {
    /// 从内向外继承最近明确范围；Some([])阻断回退，整栈None才沿原profile。
    pub(in crate::editor::workbench) fn tool_menu_scope(
        state: &EditorWorkbenchState,
    ) -> Option<&[Cow<'static, str>]> {
        state
            .scene_edit_modes
            .snapshot()
            .iter()
            .rev()
            .find_map(|id| {
                state
                    .scene_edit_mode_registry
                    .get(id)?
                    .declared_tool_menus()
            })
    }

    pub(in crate::editor::workbench) fn tool_menus_for_state(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<MenuItem> {
        let scope = Self::tool_menu_scope(state);
        Self::menu_items_for_state(state, profile)
            .into_iter()
            .filter(|menu| {
                profile.tool_shelf_menu_keys.contains(&menu.key.as_str())
                    && scope.is_none_or(|keys| keys.iter().any(|key| key == menu.key.as_str()))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tool_scope/tests.rs"]
mod tests;
