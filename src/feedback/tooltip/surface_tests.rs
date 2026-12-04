//! 提示背景/箭头共用原不透明弹层角色，文字使用配对主题前景；不模拟GPU成功。
use super::*;
use crate::core::Transform2D;
use crate::core::renderer::GlyphInfo;

fn ready(theme: crate::Theme, scale: f32) -> (UIRenderContext, Tooltip) {
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(640, 320, scale, theme);
    let title = "移动 Ctrl+Shift+Z";
    let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
    // 沿原Swash真实字形度量准备无GPU几何，不以空正文跳过前景检查。
    for glyph in &fonts
        .shape_text_at_scale(title, TOOLTIP_FONT_SIZE, scale)
        .glyphs
    {
        if let Some(raster) = fonts.rasterize(glyph) {
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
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
    let mut tooltip = Tooltip::new("", title)
        .popup_only()
        .position(80., 80.)
        .size(28., 28.);
    tooltip.update_transform(&Transform2D::identity());
    tooltip.set_open(true);
    (ctx, tooltip)
}

#[test]
fn tooltip_arrow_and_body_are_opaque_original_popover_role_in_light_dark_and_custom_theme() {
    let mut custom = crate::editor_dark_theme();
    custom.colors.bg_popover = [0.12, 0.35, 0.67, 0.22];
    for theme in [
        crate::editor_light_theme(),
        crate::editor_dark_theme(),
        custom,
    ] {
        for scale in [1., 1.25, 1.5, 2.] {
            let mut expected = theme.colors.bg_popover;
            expected[3] = 1.0;
            let (mut ctx, mut tooltip) = ready(theme.clone(), scale);
            tooltip = tooltip.placement(TooltipPlacement::Right).size(28., 40.);
            tooltip.update_transform(&Transform2D::identity());
            Component::render(&mut tooltip, &mut ctx);
            let backgrounds = ctx
                .shape_renderer
                .debug_fill_rects()
                .iter()
                .filter(|shape| shape.color == expected)
                .collect::<Vec<_>>();
            assert_eq!(backgrounds.len(), 1, "正文沿原矩形记录，三角不能伪报为矩形");
            assert!(backgrounds.iter().all(|shape| shape.color[3] == 1.));
            assert!(backgrounds.iter().any(|shape| shape.rect.width > 100.));
            let popup = tooltip.tooltip_rect();
            let points = arrow_render::expected_right_triangle(popup);
            let range = arrow_render::triangle_range(&ctx, points)
                .expect("必须找到真实三角索引，不能仅检查主题字段");
            let colors = ctx
                .shape_renderer
                .indexed_colors_for_test(range)
                .collect::<Vec<_>>();
            assert_eq!(
                colors,
                vec![expected; 3],
                "真实箭头顶点必须与正文共用不透明颜色"
            );
        }
    }
}

#[test]
fn tooltip_real_text_geometry_uses_original_matching_theme_foreground_at_all_dpi() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 1.25, 1.5, 2.] {
            let expected = theme.colors.text_primary;
            let (mut ctx, mut tooltip) = ready(theme.clone(), scale);
            Component::render(&mut tooltip, &mut ctx);
            assert!(
                !ctx.text_renderer.data.vertices.is_empty(),
                "不能用空正文满足前景颜色断言"
            );
            assert!(
                ctx.text_renderer
                    .data
                    .vertices
                    .iter()
                    .all(|v| v.color == expected),
                "不能继续使用硬编码白字破坏浅色主题对比"
            );
        }
    }
}

#[path = "surface_tests/arrow_render.rs"]
mod arrow_render;
