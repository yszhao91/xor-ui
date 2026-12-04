//! 文件上下文只投影选择/剪贴板事实，新建目录来自宿主唯一菜单。
use super::*;
use crate::{ContextMenuItem, SemanticIcon};
#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod tests;

fn convert(item: MenuItem) -> ContextMenuItem {
    let mut result = ContextMenuItem::new(&item.key, item.label);
    if item.children.is_empty() && !item.separator {
        result.command = Some(item.key);
    }
    result.icon = item.icon;
    result.shortcut = item.shortcut;
    result.disabled = item.disabled;
    result.checked = item.checked;
    result.danger = item.danger;
    result.separator = item.separator;
    result.children = item.children.into_iter().map(convert).collect();
    result
}

pub(in crate::editor::workbench) fn items(workbench: &EditorWorkbench) -> Vec<ContextMenuItem> {
    use SemanticIcon::*;
    let (selected, file, clipboard, restore, startup_scene) = workbench.read_state(|s| {
        let b = &s.project_browser;
        let entry = b.selected.as_deref().and_then(|p| tree::entry(b, p));
        (
            entry.is_some(),
            entry.is_some_and(|e| !e.directory),
            b.clipboard.is_some(),
            file_actions::restore_available(s),
            b.selected
                .as_deref()
                .is_some_and(|path| file_actions::set_main_scene_available(s, path)),
        )
    });
    let action = |key, label, shortcut, icon, enabled: bool| {
        ContextMenuItem::new(key, label)
            .icon(icon)
            .shortcut(shortcut)
            .disabled(!enabled)
    };
    let mut items = vec![
        action("project/open", "打开", "Enter", Open, selected),
        action("project/open_text", "以文本打开", "", Script, file),
    ];
    if startup_scene {
        items.push(
            ContextMenuItem::new("project/set_main_scene", t("editor.project.set_main_scene"))
                .icon(StartupScene),
        );
    }
    items.extend([
        ContextMenuItem::separator(),
        ContextMenuItem::new("new", t("file_creation.new"))
            .icon(NewFile)
            .children(
                workbench
                    .project_creation_items()
                    .into_iter()
                    .map(convert)
                    .collect(),
            ),
        ContextMenuItem::separator(),
        action("project/cut", "剪切", "Ctrl+X", Cut, selected),
        action("project/copy", "复制", "Ctrl+C", Copy, selected),
        action("project/paste", "粘贴…", "Ctrl+V", Paste, clipboard),
        ContextMenuItem::separator(),
        action(
            "project/rename",
            "重命名（包含后缀）…",
            "F2",
            Edit,
            selected,
        ),
        action(
            "project/delete",
            "移入项目回收区",
            "Delete",
            Delete,
            selected,
        )
        .danger(true),
        action("project/restore", "恢复上次删除", "Ctrl+Z", Undo, restore),
        ContextMenuItem::separator(),
        action("project/refresh", "刷新", "F5", Reimport, true),
    ]);
    items
}
