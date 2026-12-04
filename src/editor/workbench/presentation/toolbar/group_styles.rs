//! Ribbon/Shelf从同一组贡献和原设置投影读取风格，不按按钮各自猜测。
use super::super::super::*;
use crate::{CommandPaletteItem, ToolGroupInfo, ToolbarGroupStyle};
use std::collections::HashMap;

pub(super) fn defaults(commands: &[CommandPaletteItem]) -> HashMap<String, ToolbarGroupStyle> {
    ToolGroupInfo::from_commands(commands)
        .into_iter()
        .map(|group| (group.id, group.style))
        .collect()
}
pub(super) fn header(
    command: &CommandPaletteItem,
    defaults: &HashMap<String, ToolbarGroupStyle>,
    state: &EditorWorkbenchState,
) -> ToolbarItem {
    let id = command.group_key();
    let default = defaults
        .get(&id)
        .copied()
        .unwrap_or(ToolbarGroupStyle::IconAndText);
    ToolbarItem::group(
        &id,
        &command.group,
        state.command_shelf.group_style_or(&id, default),
    )
}
pub(super) fn named(
    id: &str,
    label: String,
    default: ToolbarGroupStyle,
    state: &EditorWorkbenchState,
) -> ToolbarItem {
    ToolbarItem::group(id, label, state.command_shelf.group_style_or(id, default))
}
