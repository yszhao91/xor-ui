//! 原文档文件工具的Ribbon投影，与Shelf共用同源组默认和原设置。
use super::super::super::*;
use super::{group_styles, model::fit};
pub(super) fn document_items(
    commands: &[crate::CommandPaletteItem],
    rect: Rect,
    state: &EditorWorkbenchState,
    profile: &EditorWorkbenchProfile,
) -> Vec<ToolbarItem> {
    let mut items = Vec::new();
    let styles = group_styles::defaults(commands);
    let mut group = String::new();
    for command in commands {
        let group_id = command.group_key();
        if group_id != group {
            if !items.is_empty() {
                items.push(ToolbarItem::separator());
            }
            items.push(group_styles::header(command, &styles, state));
            group = group_id;
        }
        let mut item = ToolbarItem::button(
            format!("ribbon/command/{}", command.action_id),
            &command.label,
            62.0,
        )
        .disabled(command.disabled)
        .tooltip(command.shortcut.as_ref().map_or_else(
            || command.label.clone(),
            |key| format!("{} · {key}", command.label),
        ));
        if let Some(icon) = command.icon {
            item = item.icon(icon);
        }
        items.push(item);
    }
    Toolbar::project_group_widths(&mut items);
    fit(items, rect.width, profile)
}
