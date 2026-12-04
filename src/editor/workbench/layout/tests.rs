//! 资源过滤标签换行时保持文本、绘制与命中布局一致。
use super::*;

#[test]
fn project_filters_wrap_without_overlapping_or_truncating_labels() {
    let ctx = crate::UIRenderContext::new_headless(400, 300, crate::Theme::light());
    let panel = Rect::new(20.0, 30.0, 240.0, 300.0);
    let chips = project_filter_rects(panel);
    assert_eq!(chips.len(), 8);
    assert!(chips.last().unwrap().1.y > chips[0].1.y);
    for (filter, chip) in &chips {
        assert!(chip.x >= panel.x && chip.right() <= panel.right());
        assert!(chip.width >= ctx.measure_text(&filter.display_label(), 12.0) + 16.0);
    }
    for pair in chips.windows(2) {
        let (previous, current) = (pair[0].1, pair[1].1);
        assert!(current.y > previous.y || current.x >= previous.right());
    }
    let tiles = project_asset_tile_rects(panel);
    assert!(tiles[0].y >= chips.last().unwrap().1.bottom());
}

#[test]
fn asset_cards_use_available_width_without_overflowing_their_shared_hit_rects() {
    for width in [180.0, 240.0, 360.0, 720.0, 1080.0] {
        let panel = Rect::new(20.0, 30.0, width, 320.0);
        let area = project_assets_rect(panel);
        let columns = project_tile_columns(panel);
        let tiles = project_asset_tile_rects(panel);
        assert!(!tiles.is_empty());
        assert_eq!(tiles.iter().filter(|r| r.y == area.y).count(), columns);
        for tile in tiles {
            assert!(tile.x >= area.x && tile.right() <= area.right() + 0.01);
            assert!(tile.y >= area.y && tile.bottom() <= area.bottom() + 0.01);
            let usable_width = (area.width - 12.0).max(0.0);
            assert!(
                tile.right() <= area.right() - 12.0 + 0.01,
                "正文不得覆盖滚动槽"
            );
            if usable_width >= 168.0 {
                assert!(tile.width >= 168.0);
            } else {
                // 极窄停靠窗物理宽度不足时显示完整紧凑行，不压缩预览卡片文字。
                assert_eq!(columns, 1);
                assert!((tile.width - usable_width).abs() < 0.01);
                assert!(tile.height <= 56.0);
            }
        }
    }
    assert!(project_tile_columns(Rect::new(0.0, 0.0, 1080.0, 320.0)) > 2);
}
