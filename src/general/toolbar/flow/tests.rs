//! 原流式几何回归；纯CPU布局不等于产品/DPI/图像验收。
use super::super::groups::ResolvedToolbarGroup;
use super::*;

fn groups() -> Vec<ResolvedToolbarGroup> {
    [
        (Some(0), 1..8, ToolbarGroupStyle::IconsOnly),
        (Some(8), 9..12, ToolbarGroupStyle::IconAndText),
        (Some(12), 13..17, ToolbarGroupStyle::IconsOnly),
    ]
    .into_iter()
    .map(|(header, members, style)| ResolvedToolbarGroup {
        header,
        members,
        style,
        fallback: None,
    })
    .collect()
}

#[test]
fn mixed_groups_wrap_with_one_non_overlapping_geometry_and_compact_buttons_are_smaller() {
    for width in [0.0, 8.0, 30.0, 60.0, 128.0, 260.0, 320.0, 640.0] {
        let layout = layout_groups(&groups(), width);
        for item in &layout.items {
            assert!(item.rect.x >= 0.0 && item.rect.right() <= width + 0.001);
            assert!(item.rect.y >= 0.0 && item.rect.bottom() <= layout.content_height);
            assert!(item.rect.width >= 24.0);
        }
        for (i, a) in layout.items.iter().enumerate() {
            for b in &layout.items[i + 1..] {
                let overlap = a.rect.x < b.rect.right()
                    && b.rect.x < a.rect.right()
                    && a.rect.y < b.rect.bottom()
                    && b.rect.y < a.rect.bottom();
                assert!(!overlap, "同组折行和不同组不能共享按钮命中区域");
            }
        }
        for group in &layout.groups {
            assert!(group.rect.x >= 0.0 && group.rect.right() <= width + 0.001);
        }
        if width >= 60.0 {
            let compact = layout.items.iter().find(|item| item.index == 1).unwrap();
            let labelled = layout.items.iter().find(|item| item.index == 9).unwrap();
            assert!(compact.rect.height < labelled.rect.height);
        } else if width < 32.0 {
            assert!(layout.items.is_empty(), "不可见按钮不保留幽灵命中");
        }
    }
}
