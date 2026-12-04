//! 已冻Explorer11上的同体长路径目标；Before不引用任何新多行API。
use super::*;
use crate::core::renderer::GlyphInfo;
use unicode_segmentation::UnicodeSegmentation;

fn seed_all_starts(ctx: &mut UIRenderContext, title: &str) -> usize {
    let fonts = ctx.text_renderer.font_system.clone().unwrap();
    let expected = fonts
        .shape_text_at_scale(title, 13., ctx.scale_factor)
        .glyphs
        .iter()
        .filter_map(|g| fonts.rasterize(g))
        .filter(|r| r.width > 0 && r.height > 0)
        .count();
    // 只在测试准备中枚举库的合法字素起点，覆盖软换行后的原字体subpixel key。
    for start in title.grapheme_indices(true).map(|(i, _)| i) {
        for glyph in &fonts
            .shape_text_at_scale(&title[start..], 13., ctx.scale_factor)
            .glyphs
        {
            if let Some(raster) = fonts.rasterize(glyph) {
                ctx.text_renderer.glyph_cache.insert(
                    glyph.cache_key,
                    GlyphInfo {
                        uv: [0.75, 0., 0.125, 0.25],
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
    for glyph in &fonts.shape_text_at_scale("…", 13., ctx.scale_factor).glyphs {
        if let Some(raster) = fonts.rasterize(glyph) {
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [0.75, 0., 0.125, 0.25],
                    offset_x: raster.offset_x as f32,
                    offset_y: raster.offset_y as f32,
                    width: raster.width as f32,
                    height: raster.height as f32,
                    is_color: raster.is_color,
                },
            );
        }
    }
    expected
}
fn count_tooltip(ctx: &UIRenderContext) -> usize {
    ctx.ordered_render_segments()
        .into_iter()
        .filter(|s| s.z_index >= crate::RenderLayer::TOOLTIP.z_index())
        .map(|s| {
            ctx.text_renderer.data.indices[s.text.start as usize..s.text.end as usize]
                .as_chunks::<6>()
                .0
                .iter()
                .filter(|q| ctx.text_renderer.data.vertices[q[0] as usize].uv[0] == 0.75)
                .count()
        })
        .sum()
}

#[test]
fn explorer_known_long_path_requires_complete_visible_tooltip_text() {
    let key = format!("{}{}.xmt", "工程路径".repeat(8), "e\u{301}👩‍🔬".repeat(3));
    let title = format!(
        "{PROJECT}/{key} · {}",
        xor_document::NativeKind::Material.info().title
    );
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 2.] {
            let mut rt = fixture(PROJECT);
            root(&mut rt).publish_project_directory(EditorProjectDirectoryPage {
                path: "".into(),
                offset: 0,
                total: 1,
                next_offset: None,
                entries: vec![EditorProjectEntry {
                    path: key.clone(),
                    name: key.clone(),
                    directory: false,
                    byte_len: 1,
                }],
            });
            paint(&mut rt, "", theme.clone(), scale);
            move_to(&mut rt, &key);
            assert_eq!(
                root(&mut rt)
                    .read_state(|s| s.project_browser.hovered.clone())
                    .as_deref(),
                Some(key.as_str())
            );
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(1200, 800, scale, theme.clone());
            assert!(
                ctx.measure_text(&title, 13.) > 320.,
                "必须真实超出旧单行宽度"
            );
            let expected = seed_all_starts(&mut ctx, &title);
            rt.render(&mut ctx);
            let actual = count_tooltip(&ctx);
            assert!(actual > 0, "Before必须先到真实旧Tooltip，不能缺入口假红");
            assert_eq!(actual, expected, "已知长路径不能由原单行省略冒充全显示");
            let positions: Vec<_> = ctx
                .ordered_render_segments()
                .into_iter()
                .filter(|s| s.z_index >= crate::RenderLayer::TOOLTIP.z_index())
                .flat_map(|s| ctx.shape_renderer.indexed_positions_for_test(s.shape))
                .collect();
            assert!(positions.len() >= 15);
            assert!(
                positions
                    .iter()
                    .all(|p| p[0] >= 0. && p[0] <= 1200. && p[1] >= 0. && p[1] <= 800.)
            );
            rt.dispatch_event(&UiEvent::pointer_leave());
            absent(&mut rt);
            assert!(root(&mut rt).take_host_commands().is_empty());
        }
    }
}

#[test]
fn default_tooltip_still_uses_single_line_and_original_hover_lifecycle() {
    let title = "默认单行文字".repeat(20);
    let mut tooltip = Tooltip::new("默认", &title)
        .position(40., 40.)
        .size(40., 20.);
    tooltip.update_transform(&Transform2D::identity());
    let mut rt = crate::UiRuntime::new(tooltip);
    rt.dispatch_event(&UiEvent::pointer_move(Point::new(50., 50.)));
    let mut ctx = UIRenderContext::new_headless(600, 400, crate::editor_light_theme());
    let expected = seed_all_starts(&mut ctx, &title);
    rt.render(&mut ctx);
    let actual = count_tooltip(&ctx);
    assert!(actual > 0 && actual < expected, "未显式启用时仍是旧省略行");
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|r| r.rect.height == 30. && r.rect.width <= 320.)
    );
    rt.dispatch_event(&UiEvent::pointer_leave());
    ctx.clear();
    rt.render(&mut ctx);
    assert!(
        ctx.ordered_render_segments()
            .iter()
            .all(|s| s.z_index < crate::RenderLayer::TOOLTIP.z_index())
    );
}
