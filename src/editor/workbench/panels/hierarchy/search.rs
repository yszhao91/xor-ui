//! 层级搜索控件与保留父级路径的过滤投影。
use super::{EditorEntity, editor_colors, inset_rect, projection};
use std::collections::{HashMap, HashSet};
use xor_ui::Component;
use xor_ui::core::{Rect, current_theme};
use xor_ui::{Input, InputVariant, StyleProps, TreeNode};

pub(in crate::editor::workbench) fn configure_hierarchy_search(input: &mut Input, rect: Rect) {
    let inner = inset_rect(rect, 4.0);
    let colors = editor_colors(&current_theme());
    input.size = (inner.width, 28.0);
    input.transform_mut().set_position(inner.x, inner.y);
    input.config.placeholder = xor_ui::t("editor.search_hierarchy");
    input.config.prefix_icon = Some(xor_ui::SemanticIcon::Search);
    input.config.variant = InputVariant::Outlined;
    input.config.style = Some(
        StyleProps::new()
            .size(inner.width, 28.0)
            .font_size(12.0)
            .background(colors.muted_surface)
            .border_color(colors.border)
            .border_width(1.0)
            .border_radius(5.0),
    );
}

/// 过滤仅重建视图；祖先自动展开，不修改用户原本的展开和选择状态。
pub(super) fn filtered_nodes(
    entities: &[EditorEntity],
    query: &str,
) -> (Vec<TreeNode>, Vec<String>) {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return (projection::build_nodes(entities), Vec::new());
    }
    let by_id: HashMap<&str, &EditorEntity> = entities
        .iter()
        .filter(|entity| entity.hierarchy_visible)
        .map(|entity| (entity.id.as_str(), entity))
        .collect();
    let mut kept = HashSet::new();
    let mut expanded = HashSet::new();
    for entity in by_id.values() {
        let text = format!(
            "{} {} {} {} {}",
            entity.label, entity.id, entity.actor_class_id, entity.tag, entity.layer
        )
        .to_lowercase();
        if !words.iter().all(|word| text.contains(word)) {
            continue;
        }
        kept.insert(entity.id.as_str());
        let mut parent = entity.parent_id.as_deref();
        let mut visited = HashSet::from([entity.id.as_str()]);
        while let Some(id) = parent {
            if !visited.insert(id) {
                break;
            }
            let Some(ancestor) = by_id.get(id) else {
                break;
            };
            kept.insert(id);
            // 已展开的祖先路径也已经遍历，不重复处理大型树的共享前缀。
            if !expanded.insert(id.to_string()) {
                break;
            }
            parent = ancestor.parent_id.as_deref();
        }
    }
    let filtered: Vec<EditorEntity> = entities
        .iter()
        .filter(|entity| kept.contains(entity.id.as_str()))
        .cloned()
        .collect();
    (
        projection::build_nodes(&filtered),
        expanded.into_iter().collect(),
    )
}
