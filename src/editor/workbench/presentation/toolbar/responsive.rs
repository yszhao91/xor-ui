//! 原工具栏响应式预算；压缩显示不能删除原动作名称。
use super::super::super::*;
use super::model::tooltip;
use crate::{SemanticIcon, ToolbarItemKind};

pub(super) fn fit(
    mut items: Vec<ToolbarItem>,
    width: f32,
    profile: &EditorWorkbenchProfile,
) -> Vec<ToolbarItem> {
    const GAP: f32 = 4.0;
    let config = super::model::toolbar_config(layout::toolbar_height(profile), profile);
    // 字体不可测时明确走原overflow，不用字符估算制造已容纳资格。
    let measured =
        |values: &[ToolbarItem]| Toolbar::measure_width(values, &config).unwrap_or(f32::INFINITY);
    if measured(&items) <= width {
        return items;
    }
    items.retain(|item| {
        item.kind != ToolbarItemKind::GroupLabel || item.group_presentation.is_some()
    });
    for item in &mut items {
        if !matches!(
            item.kind,
            ToolbarItemKind::Separator | ToolbarItemKind::GroupLabel
        ) && !item.key.starts_with("edit_mode/")
        {
            item.width = 34.0;
            // 收缩文字槽，原名称仍保留给提示与可访问元数据。
        }
    }
    Toolbar::project_group_widths(&mut items);
    if measured(&items) <= width {
        return items;
    }

    // 窄窗口首先牺牲父路径而不是当前上下文；完成入口保留命中区但收缩为图标。
    // 完整返回路径仍可在宽度恢复后由同一模型自动重建。
    items.retain(|item| {
        !item.key.starts_with("edit_mode/") || item.active || item.key == "edit_mode/pop"
    });
    if let Some(pop) = items.iter_mut().find(|item| item.key == "edit_mode/pop") {
        pop.width = 34.0;
        // 原名称保留，不把紧凑呈现写回动作语义。
    }
    if measured(&items) <= width {
        return items;
    }

    items.retain(|item| item.key != "toolbar/overflow");
    if profile.grouped_toolbar {
        let overflow = overflow_item(profile);
        let reserve = overflow.width + config.gap;
        let boundary = Toolbar::group_overflow_boundary(&items, &config, width, reserve)
            .unwrap_or(items.len());
        let mut visible: Vec<_> = items
            .into_iter()
            .enumerate()
            .filter(|(i, item)| {
                *i < boundary
                    || matches!(
                        item.placement,
                        ToolbarItemPlacement::End
                            | ToolbarItemPlacement::ContextStart
                            | ToolbarItemPlacement::ContextEnd
                    )
            })
            .map(|(_, item)| item)
            .collect();
        visible.push(overflow);
        return visible;
    }
    let mut visible = Vec::new();
    let mut used = 0.0;
    for item in items {
        let item_width = if item.kind == ToolbarItemKind::GroupLabel && profile.grouped_toolbar {
            0.0
        } else {
            item.width
        };
        let next = if item_width == 0.0 {
            used
        } else if visible.is_empty() {
            item_width
        } else {
            used + GAP + item_width
        };
        if next > (width - 78.0).max(0.0) {
            break;
        }
        used = next;
        visible.push(item);
    }
    visible.push(overflow_item(profile));
    visible
}

pub(super) fn overflow_item(profile: &EditorWorkbenchProfile) -> ToolbarItem {
    ToolbarItem::button(
        "toolbar/overflow",
        tooltip(profile, profile.toolbar_overflow_label),
        68.0,
    )
    .icon(SemanticIcon::ChevronDown)
    .tooltip(tooltip(profile, profile.toolbar_overflow_tooltip))
    .placement(ToolbarItemPlacement::End)
}

#[cfg(test)]
mod tests;
