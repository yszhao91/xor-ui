//! 中文、拥挤布局与字体所有者的实际几何/文字合同。
use super::*;
use crate::core::{
    Component, EventCtx, EventPropagation, FontSystem, Point, Rect, Theme, UIRenderContext, UiEvent,
};
use std::rc::Rc;

fn crowded(width: f32) -> StatusBar {
    StatusBar::new(vec![
        StatusBarItem::text("ready", "未保存").clickable(true),
        StatusBarItem::metric("document", "文档", "中文建筑园区大场景项目名称与材质编辑")
            .clickable(true),
        StatusBarItem::metric("tool", "当前工具", "移动 (W)")
            .tone(StatusBarItemTone::Accent)
            .clickable(true),
        StatusBarItem::text("guidance", "选择圆心和圆周点绘制圆，按回车完成，Esc取消")
            .tone(StatusBarItemTone::Muted),
        StatusBarItem::metric("selection", "选中", "245")
            .placement(StatusBarItemPlacement::Right)
            .clickable(true),
        StatusBarItem::text("mode", "运行中")
            .placement(StatusBarItemPlacement::Right)
            .clickable(true),
    ])
    .size(width, 28.0)
}

#[test]
fn chinese_metric_uses_actual_font_and_preserves_complete_source() {
    let ctx = UIRenderContext::new_headless(1024, 80, Theme::light());
    let bar = StatusBar::new(vec![StatusBarItem::text(
        "message",
        "选择圆心和圆周点绘制圆",
    )])
    .size(1024.0, 28.0);
    let rect = bar.item_rects()[0].1;
    assert!((rect.width - ctx.measure_text(&bar.items[0].label, 12.0) - 12.0).abs() < 0.01);
    assert!(rect.width > bar.items[0].label.chars().count() as f32 * 12.0 * 0.56 + 12.0);
    let bar = crowded(320.0);
    assert_eq!(
        bar.items[1].value.as_deref(),
        Some("中文建筑园区大场景项目名称与材质编辑")
    );
}

#[test]
fn narrow_and_wide_status_rectangles_do_not_overlap_and_click_only_visible_slots() {
    for width in [24.0, 96.0, 320.0, 800.0, 1440.0] {
        let mut bar = crowded(width);
        let rects = bar.item_rects();
        for (offset, (index, rect)) in rects.iter().enumerate() {
            assert!(rect.width > 0.0 && rect.x >= 0.0 && rect.right() <= width + 0.01);
            for (_, other) in &rects[offset + 1..] {
                assert!(rect.right() <= other.x + 0.01 || other.right() <= rect.x + 0.01);
            }
            if bar.items[*index].clickable {
                assert_eq!(
                    Component::handle_event(
                        &mut bar,
                        &mut EventCtx::default(),
                        &UiEvent::pointer_click(Point::new(rect.x + rect.width / 2.0, 14.0))
                    ),
                    EventPropagation::Stop
                );
                assert_eq!(
                    bar.take_clicked_key().as_deref(),
                    Some(bar.items[*index].key.as_str())
                );
            }
        }
        if width >= 96.0 {
            assert!(
                rects
                    .iter()
                    .any(|(index, _)| bar.items[*index].key == "mode")
            );
        }
        assert_eq!(
            Component::handle_event(
                &mut bar,
                &mut EventCtx::default(),
                &UiEvent::pointer_click(Point::new(width + 1.0, 14.0))
            ),
            EventPropagation::Continue
        );
    }
}

#[test]
fn rendered_glyphs_stay_in_allocated_text_regions_at_each_dpi_and_adopt_custom_fonts() {
    for scale in [1.0, 1.5, 2.0] {
        let mut bar = crowded(320.0);
        let mut ctx =
            UIRenderContext::new_headless_with_scale_factor(640, 80, scale, Theme::light());
        let custom = Rc::new(FontSystem::new().unwrap());
        ctx.text_renderer.font_system = Some(custom.clone());
        // 无GPU测试注入实际Swash字形位图尺寸，验证最终裁剪顶点，而非只测字符串宽度。
        assert!(!Rc::ptr_eq(bar.fonts.as_ref().unwrap(), &custom));
        for (index, rect) in bar.item_rects() {
            let fitted = crate::core::text_fit::fit_text(
                &ctx,
                &bar.items[index].display_text(),
                (rect.width - 12.0).max(0.0),
                12.0,
            );
            for glyph in &custom.shape_text_at_scale(&fitted, 12.0, scale).glyphs {
                if let Some(raster) = custom.rasterize(glyph) {
                    ctx.text_renderer.glyph_cache.insert(
                        glyph.cache_key,
                        crate::core::renderer::GlyphInfo {
                            uv: [0.0, 0.0, 1.0, 1.0],
                            offset_x: raster.offset_x as f32,
                            offset_y: raster.offset_y as f32,
                            width: raster.width as f32,
                            height: raster.height as f32,
                            is_color: raster.is_color,
                        },
                    );
                }
            }
        }
        Component::render(&mut bar, &mut ctx);
        assert!(Rc::ptr_eq(bar.fonts.as_ref().unwrap(), &custom));
        let regions: Vec<_> = bar
            .item_rects()
            .iter()
            .map(|(_, rect)| {
                Rect::new(
                    rect.x + 6.0,
                    rect.y,
                    (rect.width - 12.0).max(0.0),
                    rect.height,
                )
            })
            .collect();
        assert!(!ctx.text_renderer.data.vertices.is_empty());
        assert!(ctx.current_clip().is_none());
        for quad in ctx.text_renderer.data.vertices.as_chunks::<4>().0 {
            let min_x = quad
                .iter()
                .map(|vertex| vertex.position[0])
                .fold(f32::INFINITY, f32::min);
            let max_x = quad
                .iter()
                .map(|vertex| vertex.position[0])
                .fold(f32::NEG_INFINITY, f32::max);
            let min_y = quad
                .iter()
                .map(|vertex| vertex.position[1])
                .fold(f32::INFINITY, f32::min);
            let max_y = quad
                .iter()
                .map(|vertex| vertex.position[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(regions.iter().any(|rect| min_x >= rect.x - 0.01
                && max_x <= rect.right() + 0.01
                && min_y >= rect.y - 0.01
                && max_y <= rect.bottom() + 0.01));
        }
    }
}
