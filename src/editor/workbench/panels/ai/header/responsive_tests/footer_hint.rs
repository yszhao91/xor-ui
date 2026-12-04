//! 原Runtime真实提示行：完整字素省略，不能靠scissor把末尾字形切半。
use super::{fixture::*, *};
use crate::core::renderer::GlyphInfo;

const SIZE: f32 = 11.5;
const GLYPH_UV_WIDTH: f32 = 0.25;

/// 只向原字形缓存填原FontSystem实际栅格化结果；UV区分省略号供只读顶点核验。
fn seed_glyphs(ctx: &mut UIRenderContext, text: &str) {
    let fonts = ctx
        .text_renderer
        .font_system
        .clone()
        .expect("原真实字体系统");
    let shaped = fonts.shape_text_at_scale(text, SIZE, ctx.scale_factor);
    for glyph in &shaped.glyphs {
        if let Some(raster) = fonts.rasterize(glyph) {
            let ellipsis = text
                .get(glyph.source_range.clone())
                .is_some_and(|source| source.contains('…'));
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [if ellipsis { 0.5 } else { 0.0 }, 0.0, GLYPH_UV_WIDTH, 0.25],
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

#[test]
fn ai_footer_hint_narrow_keeps_whole_glyphs_and_visible_ellipsis_wide_keeps_full_text() {
    // 先运行宽栏正向准入，再验与已审原图相同的140逻辑像素窄栏。
    for width in [720.0, 140.0] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
                let (mut runtime, _) = fixture(width, 600.0);
                let panel = bounds_for(&mut runtime, "ai_assistant");
                let hint = geometry::hint_rect(panel, false);
                let original = root(&mut runtime).read_state(super::super::hint_text);
                let snapshot = root(&mut runtime).read_state(|state| {
                    (
                        state.ai_input.focus_registration().map(|focus| focus.id),
                        state.ai_model.draft.clone(),
                    )
                });
                let mut ctx =
                    UIRenderContext::new_headless_with_scale_factor(1200, 900, scale, theme);
                let fitted = crate::core::text_fit::fit_text(&ctx, &original, hint.width, SIZE);
                let should_shorten = ctx.measure_text(&original, SIZE) > hint.width;
                assert_eq!(should_shorten, width == 140.0, "原宽/窄字体准入");
                assert!(!fitted.is_empty(), "窄栏必须保留可读提示");
                seed_glyphs(&mut ctx, &original);
                seed_glyphs(&mut ctx, &fitted);
                runtime.render(&mut ctx);
                let glyphs = ctx
                    .text_renderer
                    .data
                    .vertices
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|quad| {
                        let x = (quad[0].position[0] + quad[2].position[0]) * 0.5;
                        let y = (quad[0].position[1] + quad[2].position[1]) * 0.5;
                        hint.contains(crate::Point::new(x, y))
                    })
                    .collect::<Vec<_>>();
                assert!(!glyphs.is_empty(), "原提示行必须实际生成真实字形顶点");
                let ellipses = glyphs.iter().filter(|quad| quad[0].uv[0] >= 0.49).count();
                assert_eq!(
                    ellipses,
                    usize::from(should_shorten),
                    "窄栏必须绘制明确省略号，宽栏保完整文字：width={width} scale={scale}"
                );
                for quad in &glyphs {
                    let span = quad[1].uv[0] - quad[0].uv[0];
                    assert!(
                        (span - GLYPH_UV_WIDTH).abs() < 0.0001,
                        "原提示末尾字形被横向裁切：width={width} scale={scale} uv={span}"
                    );
                    assert!(quad.iter().all(|vertex| {
                        vertex.position[0] >= hint.x - 0.01
                            && vertex.position[0] <= hint.right() + 0.01
                    }));
                }
                assert_eq!(
                    root(&mut runtime).read_state(|state| {
                        (
                            state.ai_input.focus_registration().map(|focus| focus.id),
                            state.ai_model.draft.clone(),
                        )
                    }),
                    snapshot,
                    "只绘制提示，不改变原Input/草稿"
                );
                assert!(root(&mut runtime).take_host_commands().is_empty());
            }
        }
    }
}

#[path = "footer_hint/context_chips.rs"]
mod context_chips;
