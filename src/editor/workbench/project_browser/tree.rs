//! 按已装载目录构造Tree；不递归读取磁盘或将文件映射成场景实体。
use super::*;
use crate::{TreeConfig, TreeNode};
pub(super) fn rebuild(state: &mut ProjectBrowserState) {
    let expanded = state.explorer.get_expanded_keys();
    let row = state.explorer.current_scroll_row();
    state.explorer = make(nodes(state, "", true))
        .expanded_keys(expanded)
        .scroll_row(row)
        .selected_keys(state.selected.clone())
        .hovered_key(state.hovered.clone());
    state.resources = make(nodes(state, &state.current, false))
        .selected_keys(state.selected.clone())
        .hovered_key(state.hovered.clone());
}
fn make(nodes: Vec<TreeNode>) -> Tree {
    let colors = theme::editor_colors(&crate::current_theme());
    let mut config = TreeConfig::new()
        .text_style(StyleProps::new().color(colors.text).font_size(13.0))
        .hover_style(StyleProps::new().background(colors.hover_surface))
        .selected_style(StyleProps::new().background(colors.active_surface));
    config.row_height = 22.0;
    config.indent = 16.0;
    Tree::new(config, nodes)
}
fn nodes(state: &ProjectBrowserState, path: &str, recursive: bool) -> Vec<TreeNode> {
    let light = crate::current_theme().colors.text_primary[0] < 0.5;
    let inline = state
        .inline
        .as_ref()
        .filter(|e| e.parent == path && e.action != "project/rename");
    let placeholder = || {
        inline
            .map(|edit| {
                TreeNode::new(&edit.row, "").with_icon_key(crate::file_icon_key(
                    &naming::new_name(&edit.action, edit.input.value()),
                    edit.action == "project/new_folder",
                    false,
                    light,
                ))
            })
            .into_iter()
            .collect::<Vec<_>>()
    };
    let Some(page) = state.pages.get(path) else {
        let mut result = placeholder();
        result.extend(vec![
            TreeNode::new(format!("\0pending:{path}"), t("editor.project.loading"))
                .selectable(false),
        ]);
        return result;
    };
    let mut nodes = page
        .entries
        .iter()
        .map(|entry| {
            let mut node =
                TreeNode::new(&entry.path, &entry.name).with_icon_key(crate::file_icon_key(
                    &entry.name,
                    entry.directory,
                    state.explorer.get_expanded_keys().contains(&entry.path),
                    light,
                ));
            if entry.directory {
                node = node.with_expanded_icon_key(crate::file_icon_key(
                    &entry.name,
                    true,
                    true,
                    light,
                ));

                if recursive {
                    node.children = nodes(state, &entry.path, true);
                }
            }
            node
        })
        .collect::<Vec<_>>();
    let mut head = placeholder();
    head.append(&mut nodes);
    let mut nodes = head;
    if let Some(offset) = page.next_offset {
        nodes.push(TreeNode::new(
            format!("\0more:{offset}:{path}"),
            t("editor.project.more"),
        ));
    }
    nodes
}
pub(super) fn entry<'a>(
    state: &'a ProjectBrowserState,
    path: &str,
) -> Option<&'a EditorProjectEntry> {
    state
        .pages
        .values()
        .flat_map(|p| p.entries.iter())
        .find(|e| e.path == path)
}
pub(super) fn visible_keys(state: &ProjectBrowserState, recursive: bool) -> Vec<String> {
    fn append(
        state: &ProjectBrowserState,
        path: &str,
        expanded: &HashSet<String>,
        keys: &mut Vec<String>,
    ) {
        if let Some(page) = state.pages.get(path) {
            for entry in &page.entries {
                keys.push(entry.path.clone());
                if entry.directory && expanded.contains(&entry.path) {
                    append(state, &entry.path, expanded, keys);
                }
            }
        }
    }
    let mut keys = Vec::new();
    let expanded = if recursive {
        state.explorer.get_expanded_keys().into_iter().collect()
    } else {
        HashSet::new()
    };
    append(
        state,
        if recursive { "" } else { &state.current },
        &expanded,
        &mut keys,
    );
    keys
}
