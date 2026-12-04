//! 真实文字尺寸、窗口边缘级联避让与逐面板滚动布局。
use super::popup::{POPUP_ROW_HEIGHT, measure_menu_text};
use super::*;
const PADDING: f32 = 4.0;

pub(in crate::navigation) fn build_panels<'a>(
    mode: MenuMode,
    root_rect: Rect,
    root: &'a MenuItem,
    open_path: &[String],
    layout: PanelLayout<'_>,
) -> Vec<MenuPanel<'a>> {
    let mut panels = Vec::new();
    let mut items = root.children.as_slice();
    let mut parent_path = Vec::new();
    let mut anchor = root_rect;
    for depth in 0..=open_path.len() {
        if items.is_empty() {
            break;
        }
        let width = items
            .iter()
            .filter(|item| !item.separator)
            .map(|item| {
                measure_menu_text(&item.label, 13.0)
                    + item
                        .shortcut
                        .as_ref()
                        .map_or(0.0, |s| measure_menu_text(s, 12.0) + 12.0)
                    + 64.0
            })
            .fold(layout.width, f32::max)
            .min(420.0);
        let natural = items.iter().map(row_height).sum::<f32>() + PADDING * 2.0;
        let (width, height) = layout.viewport.map_or((width, natural), |view| {
            (
                width.min((view.width - 8.0).max(1.0)),
                natural.min((view.height - 8.0).max(1.0)),
            )
        });
        let horizontal = depth == 0 && mode == MenuMode::Horizontal;
        let mut x = if horizontal {
            anchor.x
        } else {
            anchor.right() - 2.0
        };
        let mut y = if horizontal {
            anchor.bottom()
        } else {
            anchor.y - PADDING
        };
        if let Some(view) = layout.viewport {
            if !horizontal && x + width > view.right() - 4.0 {
                x = anchor.x - width + 2.0;
            }
            if horizontal && y + height > view.bottom() - 4.0 && anchor.y - height >= view.y + 4.0 {
                y = anchor.y - height;
            }
            x = x.clamp(view.x + 4.0, (view.right() - width - 4.0).max(view.x + 4.0));
            y = y.clamp(
                view.y + 4.0,
                (view.bottom() - height - 4.0).max(view.y + 4.0),
            );
        }
        let rect = Rect::new(x, y, width, height);
        let max_scroll = (natural - height).max(0.0);
        let scroll = layout
            .scroll_offsets
            .get(depth)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, max_scroll);
        let mut row_y = y + PADDING - scroll;
        let mut rows = Vec::new();
        for item in items {
            let h = row_height(item);
            if row_y >= y + PADDING - 0.01 && row_y + h <= rect.bottom() - PADDING + 0.01 {
                rows.push(MenuRow {
                    item,
                    rect: Rect::new(x, row_y, width, h),
                    parent_path: parent_path.clone(),
                });
            }
            row_y += h;
        }
        let next = open_path
            .get(depth)
            .and_then(|key| {
                rows.iter().find(|row| {
                    row.item.key == *key
                        && !row.item.disabled
                        && !row.item.separator
                        && !row.item.children.is_empty()
                })
            })
            .map(|row| (row.item, row.rect));
        panels.push(MenuPanel {
            rect,
            rows,
            max_scroll,
            scroll_offset: scroll,
        });
        let Some((next, next_row)) = next else {
            break;
        };
        items = &next.children;
        anchor = Rect::new(rect.x, next_row.y, rect.width, next_row.height);
        parent_path.push(next.key.clone());
    }
    panels
}

pub(in crate::navigation) fn row_height(item: &MenuItem) -> f32 {
    if item.separator {
        9.0
    } else {
        POPUP_ROW_HEIGHT
    }
}
