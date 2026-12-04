//! 工具页真正只用一个Toolbar；分组风格、原目录/折叠与设置意图各归原所有者。
use super::*;
use crate::{SemanticIcon as I, ToolbarGroupStyle as S, Transform2D};
fn fixture() -> CommandShelf {
    let mut shelf = CommandShelf::default();
    shelf.set_items(vec![
        CommandPaletteItem::new("move", "移动")
            .icon(I::Move3D)
            .tool_group("transform", "变换", S::IconsOnly),
        CommandPaletteItem::new("rotate", "旋转")
            .icon(I::Rotate3D)
            .tool_group("transform", "变换", S::IconsOnly),
        CommandPaletteItem::new("line", "线段")
            .icon(I::Line)
            .tool_group("draw", "绘制", S::IconAndText),
    ]);
    shelf.set_bounds(Rect::new(20.0, 30.0, 380.0, 600.0));
    shelf.update_transform(&Transform2D::identity());
    shelf
}
#[test]
fn same_body_mixes_styles_and_catalog_refresh_keeps_search_and_toolbar_identity() {
    let mut shelf = fixture();
    shelf.refresh_content();
    let id = shelf.content.borrow().toolbar.focus_id();
    let rects = shelf.shelf_layout();
    assert_eq!(rects.items[0].1.width, 28.0);
    assert_eq!(rects.items[2].1.height, 36.0);
    shelf.search.set_value("线段");
    shelf.select_category(Some("变换".into()));
    let mut items = shelf.items.clone();
    items[2].disabled = true;
    shelf.set_items(items);
    shelf.refresh_content();
    assert_eq!(shelf.content.borrow().toolbar.focus_id(), id);
    assert_eq!(shelf.matching_indices(), [2]);
    assert_eq!(shelf.search.value(), "线段");
    assert_eq!(shelf.selected_category(), Some("变换"));
}
#[test]
fn settings_intent_is_stable_bounded_and_does_not_apply_before_original_owner() {
    let mut shelf = fixture();
    let initial = shelf.style_revision();
    assert!(shelf.request_group_style("transform", S::IconAndText));
    assert_eq!(shelf.style_revision(), initial);
    assert_eq!(shelf.group_style("transform"), S::IconsOnly);
    assert!(!shelf.request_group_style("unknown", S::IconsOnly));
    let event = shelf.take_group_style_change().unwrap();
    assert_eq!(event.group_id, "transform");
    assert_eq!(
        serde_json::to_string(&event).unwrap(),
        r#"{"group_id":"transform","style":"icon-and-text"}"#
    );
    assert!(shelf.take_group_style_change().is_none());
    assert!(shelf.set_group_style(event.group_id, event.style));
    assert!(!shelf.set_group_style("transform", S::IconAndText));
    assert_eq!(shelf.shelf_layout().items[0].1.height, 36.0);
    assert!(shelf.take_group_style_change().is_none());
    shelf.set_items(vec![
        CommandPaletteItem::new("legacy", "兼容工具").group("旧插件显示名"),
    ]);
    assert!(!shelf.request_group_style("legacy:旧插件显示名", S::IconsOnly));
}
#[test]
fn conflict_or_missing_icon_never_produces_mixed_style_within_one_group() {
    let mut shelf = fixture();
    shelf.items[1].group_style = S::IconAndText;
    let groups = ToolGroupInfo::from_commands(&shelf.items);
    assert!(groups[0].conflicting_defaults);
    assert_eq!(groups[0].style, S::IconAndText);
    let mut items = shelf.items.clone();
    items[1].group_style = S::IconsOnly;
    items[1].icon = None;
    shelf.set_items(items);
    assert_eq!(shelf.shelf_layout().items[0].1.height, 36.0);
    assert_eq!(shelf.group_fallbacks().len(), 1);
}
#[test]
fn collapse_keeps_same_toolbar_header_and_search_reveals_matching_tools() {
    let mut shelf = fixture();
    shelf.collapsed.insert("transform".into());
    shelf.collapsed_revision += 1;
    let layout = shelf.shelf_layout();
    assert_eq!(layout.groups.len(), 2);
    assert_eq!(layout.items.len(), 1);
    shelf.search.set_value("移动");
    let layout = shelf.shelf_layout();
    assert_eq!(layout.items.len(), 1);
    assert_eq!(shelf.items[layout.items[0].0].action_id, "move");
    assert!(shelf.collapsed.contains("transform"));
    let header = layout.groups[0].2;
    let world = Point::new(header.x + 21.0, layout.viewport.y + header.y + 31.0);
    assert_eq!(shelf.tool_group_at(world).unwrap().id, "transform");
}

#[test]
fn settings_snapshot_removal_restores_group_defaults_with_one_revision() {
    let mut shelf = fixture();
    let before = shelf.style_revision();
    assert!(shelf.set_group_styles(std::collections::BTreeMap::from([
        ("transform".into(), S::IconAndText),
        ("draw".into(), S::IconsOnly)
    ])));
    assert_eq!(shelf.style_revision(), before + 1);
    assert_eq!(shelf.shelf_layout().items[0].1.height, 36.0);
    assert!(shelf.set_group_styles(std::collections::BTreeMap::new()));
    assert_eq!(shelf.shelf_layout().items[0].1.width, 28.0);
    assert!(!shelf.set_group_styles(std::collections::BTreeMap::new()));
    assert!(shelf.take_group_style_change().is_none());
}
