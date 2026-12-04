//! 菜单面板、分列标签、快捷键及子菜单箭头绘制。
use super::*;

pub(super) fn union_rect(left: Rect, right: Rect) -> Rect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = left.right().max(right.right());
    let bottom = (left.y + left.height).max(right.y + right.height);
    Rect::new(x, y, right_edge - x, bottom - y)
}

pub(super) fn render_menu_surface(
    ctx: &mut UIRenderContext,
    menu: Rect,
    items: &[ContextMenuItem],
    rects: &[(usize, Rect)],
    hovered_key: Option<&str>,
    theme: &crate::core::Theme,
) {
    paint_popup_surface(ctx, menu, theme);
    ctx.push_clip(menu);
    for (index, rect) in rects.iter().copied() {
        let Some(item) = items.get(index) else {
            continue;
        };
        paint_popup_row(
            ctx,
            rect,
            PopupRow {
                label: &item.label,
                shortcut: item.shortcut.as_deref(),
                icon: item.icon,
                disabled: item.disabled,
                danger: item.danger,
                checked: item.checked,
                separator: item.separator,
                branch: !item.children.is_empty(),
                hovered: hovered_key == Some(item.key.as_str()),
            },
            theme,
        );
    }
    ctx.pop_clip();
}
