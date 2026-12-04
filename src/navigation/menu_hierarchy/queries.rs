//! 菜单命中与命令路径合同，分隔行绝不参与执行。
use super::*;
pub(in crate::navigation) fn hit_test<'panel, 'item>(
    panels: &'panel [MenuPanel<'item>],
    point: Point,
) -> Option<&'panel MenuRow<'item>> {
    panels
        .iter()
        .rev()
        .flat_map(|panel| panel.rows.iter())
        .find(|row| !row.item.disabled && !row.item.separator && row.rect.contains(point))
}
pub(in crate::navigation) fn contains(panels: &[MenuPanel<'_>], point: Point) -> bool {
    panels.iter().any(|panel| panel.rect.contains(point))
}
pub(in crate::navigation) fn bounds(menu: Rect, panels: &[MenuPanel<'_>]) -> Rect {
    panels.iter().fold(menu, |bounds, panel| {
        let x = bounds.x.min(panel.rect.x);
        let y = bounds.y.min(panel.rect.y);
        Rect::new(
            x,
            y,
            bounds.right().max(panel.rect.right()) - x,
            bounds.bottom().max(panel.rect.bottom()) - y,
        )
    })
}
/// 已有绝对命令键原样返回，相对键按父分类拼接。
pub(in crate::navigation) fn command_key(root: &str, parent_path: &[String], leaf: &str) -> String {
    if leaf.contains('/') {
        leaf.to_string()
    } else {
        std::iter::once(root)
            .chain(parent_path.iter().map(String::as_str))
            .chain(std::iter::once(leaf))
            .collect::<Vec<_>>()
            .join("/")
    }
}
