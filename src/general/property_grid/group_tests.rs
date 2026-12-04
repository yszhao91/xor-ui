//! 展示分组不能改变字段身份、作者值或历史；搜索和显式定位可揭示折叠字段。
use super::*;
#[test]
fn groups_keep_non_contiguous_original_items_search_and_fold_state() {
    let group = PropertyGridGroup::new("advanced", "高级采样", false);
    let mut a = PropertyGridItem::number("a", "采样A", 1.0);
    a.group = Some(group.clone());
    let mut b = PropertyGridItem::number("b", "采样B", 2.0);
    b.group = Some(group);
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "mat",
        "材质",
        vec![a, PropertyGridItem::number("common", "常用", 3.0), b],
    )]);
    let before = grid.sections[0]
        .items
        .iter()
        .map(|i| i.value.clone())
        .collect::<Vec<_>>();
    assert!(grid.property_field_rect("common").is_some());
    assert!(grid.property_field_rect("a").is_none());
    grid.toggle_group(0, 0);
    assert!(grid.take_action().is_none());
    assert!(grid.property_field_rect("a").is_some());
    assert!(grid.property_field_rect("b").is_some());
    assert_eq!(
        grid.rows()
            .iter()
            .filter(|r| matches!(r.target, PropertyGridTarget::Group(..)))
            .count(),
        1
    );
    grid.toggle_group(0, 0);
    grid.sections[0].expanded = false;
    grid.set_query("高级采样");
    assert!(grid.property_field_rect("a").is_some());
    assert!(grid.property_field_rect("b").is_some());
    grid.set_query("");
    grid.sections[0].expanded = true;
    assert!(grid.property_field_rect("a").is_none());
    grid.reveal_property_group("b");
    assert!(grid.property_field_rect("b").is_some());
    assert_eq!(
        grid.sections[0]
            .items
            .iter()
            .map(|i| i.value.clone())
            .collect::<Vec<_>>(),
        before
    );
}
