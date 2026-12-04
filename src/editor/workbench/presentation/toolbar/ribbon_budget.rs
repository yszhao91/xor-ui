//! 按完整工具族收敛原Ribbon，测量与布局由同一个公共span Owner负责。
use super::super::super::*;

pub(super) fn fit_groups(
    items: Vec<ToolbarItem>,
    width: f32,
    profile: &EditorWorkbenchProfile,
) -> Vec<ToolbarItem> {
    let config = super::model::toolbar_config(layout::toolbar_height(profile), profile);
    let Some(boundary) = Toolbar::group_overflow_boundary(&items, &config, width, 0.0) else {
        return items;
    };
    let label = items
        .get(boundary)
        .map(|item| item.label.clone())
        .unwrap_or_default();
    if label.is_empty() {
        return items;
    }
    let mut candidate: Vec<_> = items
        .iter()
        .enumerate()
        .filter(|(i, item)| *i < boundary || item.placement != ToolbarItemPlacement::Start)
        .map(|(_, item)| item.clone())
        .collect();
    let collapsed = ToolbarItem::dropdown(
        format!("ribbon/group/{label}"),
        label.rsplit(" › ").next().unwrap_or(&label),
        68.0,
    )
    .icon(crate::SemanticIcon::ChevronDown)
    .tooltip(&label);
    let insert = candidate
        .iter()
        .position(|item| item.placement == ToolbarItemPlacement::End)
        .unwrap_or(candidate.len());
    candidate.insert(insert, collapsed);
    if Toolbar::measure_width(&candidate, &config).is_some_and(|needed| needed <= width) {
        candidate
    } else {
        // 不能画完整族菜单则保原列表，由原responsive装全局overflow；不默默删掉回退入口。
        items
    }
}
