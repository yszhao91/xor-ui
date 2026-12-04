//! 资源面板的响应式工具区、卡片与命中共用几何。
use super::{AssetFilter, Rect, inset_rect};

pub(in crate::editor::workbench) const PROJECT_PREVIEW_HEIGHT: f32 = 132.0;

fn filter_width(filter: AssetFilter) -> f32 {
    filter
        .display_label()
        .chars()
        .map(|ch| if ch.is_ascii() { 7.2 } else { 12.0 })
        .sum::<f32>()
        + 20.0
}

/// 宽面板搜索与过滤同行；判定按当前语言全部标签宽度，避免固定断点压缩文本。
fn inline_tools(rect: Rect) -> bool {
    let required = AssetFilter::all()
        .into_iter()
        .map(filter_width)
        .sum::<f32>()
        + 7.0 * 8.0;
    rect.width >= required + 160.0 + 16.0
}

pub(in crate::editor::workbench) fn project_filter_rects(rect: Rect) -> Vec<(AssetFilter, Rect)> {
    let inner = inset_rect(rect, 4.0);
    let filters = AssetFilter::all();
    let gap = if inner.width < 286.0 { 4.0 } else { 8.0 };
    let inline = inline_tools(inner);
    let start_x = if inline {
        project_search_row_rect(rect).right() + 16.0
    } else {
        inner.x
    };
    let mut chip_x = start_x;
    let mut chip_y = inner.y + if inline { 3.0 } else { 36.0 };
    filters
        .into_iter()
        .map(|filter| {
            // 按本地化文本留出 12px 字号与左右内边距，窄面板换行而不压缩文字。
            let width = filter_width(filter).min(inner.width.max(0.0));
            if chip_x > inner.x && chip_x + width > inner.right() {
                chip_x = start_x;
                chip_y += 26.0;
            }
            let rect = Rect::new(chip_x, chip_y, width, 22.0);
            chip_x += width + gap;
            (filter, rect)
        })
        .collect()
}

pub(in crate::editor::workbench) fn project_asset_tile_rects(rect: Rect) -> Vec<Rect> {
    let mut inner = project_assets_rect(rect);
    inner.width = (inner.width - 12.0).max(0.0);
    let tile_gap = 12.0;
    let tile_columns = project_tile_columns(rect);
    let tile_width =
        ((inner.width - tile_gap * (tile_columns - 1) as f32) / tile_columns as f32).max(0.0);
    let tiles_y = inner.y;
    let available_height = inner.height;
    if available_height < 24.0 {
        return Vec::new();
    }
    // 有空间时呈现真实预览；极矮停靠区仍沿用紧凑行，显示与滚动共用此高度。
    let tile_height = if available_height >= PROJECT_PREVIEW_HEIGHT && tile_width >= 168.0 {
        PROJECT_PREVIEW_HEIGHT
    } else {
        56.0_f32.min(available_height)
    };

    (0..)
        .map_while(|index| {
            let col = index % tile_columns;
            let row = index / tile_columns;
            let x = inner.x + col as f32 * (tile_width + tile_gap);
            let y = tiles_y + row as f32 * (tile_height + tile_gap);
            let tile = Rect::new(x, y, tile_width, tile_height);
            if tile.bottom() <= inner.bottom() + 0.01 {
                Some(tile)
            } else {
                None
            }
        })
        .collect()
}

fn project_search_row_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    let filters = AssetFilter::all()
        .into_iter()
        .map(filter_width)
        .sum::<f32>()
        + 7.0 * 8.0;
    let width = if inline_tools(inner) {
        inner.width - filters - 16.0
    } else {
        inner.width
    };
    Rect::new(inner.x, inner.y, width, 28.0)
}

pub(in crate::editor::workbench) fn project_search_rect(rect: Rect) -> Rect {
    let r = project_search_row_rect(rect);
    let width = (r.width * 0.38).clamp(68.0, 180.0).min(r.width * 0.5);
    Rect::new(r.x, r.y, (r.width - width - 8.0).max(1.0), r.height)
}
pub(in crate::editor::workbench) fn project_directory_rect(rect: Rect) -> Rect {
    let r = project_search_row_rect(rect);
    let search = project_search_rect(rect);
    Rect::new(
        search.right() + 8.0,
        r.y,
        (r.right() - search.right() - 8.0).max(1.0),
        r.height,
    )
}

pub(in crate::editor::workbench) fn project_tile_columns(rect: Rect) -> usize {
    // 展开底部资源区后按可读卡片宽度增加列数；命中和滚动共用这一列数。
    (((inset_rect(rect, 4.0).width - 12.0).max(0.0) + 12.0) / (168.0 + 12.0))
        .floor()
        .max(1.0) as usize
}

pub(in crate::editor::workbench) fn project_assets_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    let top = project_filter_rects(rect)
        .last()
        .map_or(inner.y + 36.0, |(_, chip)| chip.bottom())
        .max(project_search_rect(rect).bottom())
        + 10.0;
    Rect::new(
        inner.x,
        top,
        inner.width,
        (project_footer_rect(rect).y - top - 8.0).max(0.0),
    )
}

/// 资源计数与选中路径属于资源面板，不能侵入资产卡片或全局状态栏。
pub(in crate::editor::workbench) fn project_footer_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    let height = 24.0_f32.min(inner.height);
    Rect::new(inner.x, inner.bottom() - height, inner.width, height)
}
