//! 原Toolbar回归：同一原Toolbar的组风格独立、组内统一，语义信息保持。
use super::*;
use crate::SemanticIcon;

fn header(id: &str, label: &str) -> ToolbarItem {
    let mut item = ToolbarItem::group_label(label, 40.0);
    item.key = id.into();
    item
}
fn command(key: &str, icon: Option<SemanticIcon>) -> ToolbarItem {
    let mut item = ToolbarItem::button(key, format!("完整名称{key}"), 68.0)
        .tooltip(format!("完整名称{key} · Ctrl+K"));
    item.icon = icon;
    item
}

#[test]
fn adjacent_groups_derive_one_style_per_group_without_erasing_labels() {
    let items = vec![
        header("move", "变换"),
        command("move/x", Some(SemanticIcon::Move3D)),
        command("move/y", Some(SemanticIcon::Rotate3D)),
        header("create", "创建"),
        command("create/line", Some(SemanticIcon::Line)),
        command("create/circle", Some(SemanticIcon::Circle)),
        header("inspect", "检查"),
        command("inspect/a", Some(SemanticIcon::Pointer)),
    ];
    let before: Vec<_> = items
        .iter()
        .map(|item| (&item.label, &item.tooltip))
        .collect();
    let calls = std::cell::Cell::new(0);
    let groups = resolve_groups(&items, |header| {
        calls.set(calls.get() + 1);
        if header.key == "create" {
            ToolbarGroupStyle::IconAndText
        } else {
            ToolbarGroupStyle::IconsOnly
        }
    });
    assert_eq!(calls.get(), 3, "只解析组配置，不逐按钮查找组");
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].members, 1..3);
    assert_eq!(groups[1].members, 4..6);
    assert_eq!(groups[2].members, 7..8);
    assert_eq!(groups[0].style, ToolbarGroupStyle::IconsOnly);
    assert_eq!(groups[1].style, ToolbarGroupStyle::IconAndText);
    assert_eq!(groups[2].style, ToolbarGroupStyle::IconsOnly);
    assert_eq!(
        items
            .iter()
            .map(|item| (&item.label, &item.tooltip))
            .collect::<Vec<_>>(),
        before
    );
}

#[test]
fn missing_icon_or_semantic_name_keeps_the_whole_group_in_text_style() {
    for missing_name in [false, true] {
        let mut invalid = command("unknown", None);
        if missing_name {
            invalid.icon = Some(SemanticIcon::Circle);
            invalid.label.clear();
            invalid.tooltip = None;
        }
        let items = vec![
            header("draw", "绘制"),
            command("line", Some(SemanticIcon::Line)),
            invalid,
        ];
        let groups = resolve_groups(&items, |_| ToolbarGroupStyle::IconsOnly);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].style, ToolbarGroupStyle::IconAndText);
        assert_eq!(
            groups[0].fallback,
            Some(if missing_name {
                ToolbarGroupFallback::MissingName
            } else {
                ToolbarGroupFallback::MissingIcon
            })
        );
    }
}

#[test]
fn empty_collapsed_group_keeps_its_header_and_placement_boundary_does_not_leak_style() {
    let items = vec![
        header("collapsed", "已收起组"),
        header("draw", "绘制"),
        command("line", Some(SemanticIcon::Line)),
        command("finish", Some(SemanticIcon::Confirm)).placement(ToolbarItemPlacement::End),
    ];
    let groups = resolve_groups(&items, |_| ToolbarGroupStyle::IconsOnly);
    assert_eq!(groups[0].header, Some(0));
    assert_eq!(groups[0].members, 1..1);
    assert_eq!(groups[1].members, 2..3);
    assert_eq!(groups[1].style, ToolbarGroupStyle::IconsOnly);
    assert_eq!(groups[2].members, 3..4);
    assert_eq!(groups[2].style, ToolbarGroupStyle::IconAndText);
}
