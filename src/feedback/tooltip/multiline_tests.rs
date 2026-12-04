//! 新模式实际逻辑Rect/字体raster/clip合同；默认单行的既有合同不改。
use super::*;
use crate::UiRuntime;
use crate::core::renderer::GlyphInfo;

fn root(rt: &mut UiRuntime) -> &mut Tooltip {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn open(text: &str, width: f32, lines: usize) -> UiRuntime {
    let mut tip = Tooltip::new("", text)
        .show_trigger(false)
        .multiline(width, lines)
        .position(0., 0.)
        .size(1., 1.);
    tip.update_transform(&crate::Transform2D::identity());
    let mut rt = UiRuntime::new(tip);
    rt.dispatch_event(&UiEvent::pointer_move(Point::new(0.5, 0.5)));
    rt
}
fn seed(ctx: &mut UIRenderContext, lines: &[String]) -> Vec<(f32, f32)> {
    let fonts = ctx.text_renderer.font_system.clone().unwrap();
    let mut sizes = Vec::new();
    for line in lines {
        for glyph in &fonts
            .shape_text_at_scale(line, 13., ctx.scale_factor)
            .glyphs
        {
            if let Some(raster) = fonts.rasterize(glyph) {
                if raster.width == 0 || raster.height == 0 {
                    continue;
                }
                sizes.push((
                    raster.width as f32 / ctx.scale_factor,
                    raster.height as f32 / ctx.scale_factor,
                ));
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
    sizes
}
fn assert_window(ctx: &UIRenderContext) {
    for segment in ctx.ordered_render_segments() {
        for p in ctx.shape_renderer.indexed_positions_for_test(segment.shape) {
            assert!(
                p[0] >= -0.01
                    && p[1] >= -0.01
                    && p[0] <= ctx.width as f32 + 0.01
                    && p[1] <= ctx.height as f32 + 0.01,
                "{p:?}"
            );
        }
    }
    for v in &ctx.text_renderer.data.vertices {
        assert!(
            v.position[0] >= 0.
                && v.position[1] >= 0.
                && v.position[0] <= ctx.width as f32
                && v.position[1] <= ctx.height as f32
        );
    }
}

#[test]
fn explicit_multiline_keeps_complete_graphemes_real_ink_and_window_bounds() {
    let title = format!("{}e\u{301}👩‍🔬", "工程路径".repeat(10));
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 2.] {
            let mut rt = open(&title, 320., 8);
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(600, 400, scale, theme.clone());
            rt.render(&mut ctx);
            let layout = root(&mut rt).multiline_layout.as_ref().unwrap().clone();
            assert!(layout.lines.len() > 1 && layout.size.1 > 30.);
            assert_eq!(layout.lines.concat(), title);
            assert!(
                layout
                    .lines
                    .iter()
                    .all(|s| ctx.measure_text(s, 13.) <= layout.size.0 - 24. + 0.01)
            );
            let sizes = seed(&mut ctx, &layout.lines);
            ctx.clear();
            rt.render(&mut ctx);
            assert_window(&ctx);
            let quads: Vec<_> = ctx
                .ordered_render_segments()
                .into_iter()
                .filter(|s| s.z_index >= RenderLayer::TOOLTIP.z_index())
                .flat_map(|s| {
                    ctx.text_renderer.data.indices[s.text.start as usize..s.text.end as usize]
                        .as_chunks::<6>()
                        .0
                        .iter()
                })
                .collect();
            assert_eq!(quads.len(), sizes.len());
            for (q, (width, height)) in quads.into_iter().zip(sizes) {
                let bounds = q
                    .iter()
                    .map(|i| ctx.text_renderer.data.vertices[*i as usize].position)
                    .fold(
                        (
                            f32::INFINITY,
                            f32::INFINITY,
                            f32::NEG_INFINITY,
                            f32::NEG_INFINITY,
                        ),
                        |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])),
                    );
                assert!(
                    (bounds.2 - bounds.0 - width).abs() < 0.01
                        && (bounds.3 - bounds.1 - height).abs() < 0.01,
                    "完整路径每个字形墨迹不得被clip截一半：{bounds:?} {width} {height}"
                );
            }
        }
    }
}

#[test]
fn multiline_tiny_windows_hide_unfit_text_and_tall_text_has_explicit_marker() {
    for (width, height) in [(1, 1), (20, 20), (80, 36), (320, 120)] {
        let mut rt = open(&"长路径".repeat(100), 320., 64);
        let mut ctx = UIRenderContext::new_headless(width, height, crate::editor_light_theme());
        rt.render(&mut ctx);
        let layout = root(&mut rt).multiline_layout.as_ref().unwrap().clone();
        if height <= 36 {
            assert!(layout.lines.is_empty());
            assert_eq!(ctx.shape_renderer.geometry_counts(), (0, 0));
        } else {
            assert!(layout.lines.last().unwrap().ends_with('…'));
            assert!(layout.lines.len() <= 64 && layout.size.1 <= height as f32 - 24.);
        }
        assert_window(&ctx);
    }
}

#[test]
fn multiline_axis_and_non_axis_geometry_remain_inside_actual_viewport() {
    for parent in [
        crate::Transform2D {
            m11: 1.,
            m12: 0.,
            m13: 280.,
            m21: 0.,
            m22: 1.,
            m23: 160.,
        },
        crate::Transform2D {
            m11: 0.8,
            m12: -0.6,
            m13: 100.,
            m21: 0.6,
            m22: 0.8,
            m23: 50.,
        },
    ] {
        let mut tip = Tooltip::new("", "路径".repeat(30))
            .show_trigger(false)
            .multiline(320., 8)
            .size(20., 20.);
        tip.update_transform(&parent);
        let p = parent.transform_point(10., 10.);
        let mut rt = UiRuntime::new(tip);
        rt.dispatch_event(&UiEvent::pointer_move(Point::new(p.0, p.1)));
        let mut ctx = UIRenderContext::new_headless(320, 200, crate::editor_light_theme());
        ctx.set_transform(parent);
        rt.render(&mut ctx);
        let layout = root(&mut rt).multiline_layout.as_ref().unwrap().clone();
        assert!(
            !layout.lines.is_empty(),
            "有限非轴/位移夹具必须真实产生弹层"
        );
        seed(&mut ctx, &layout.lines);
        ctx.clear();
        rt.render(&mut ctx);
        assert!(
            ctx.ordered_render_segments()
                .iter()
                .any(|s| { s.z_index >= RenderLayer::TOOLTIP.z_index() && !s.shape.is_empty() })
        );
        // 此合同只约束真实输出包络/clip，不把原文字平移通路冒称旋转字形质量。
        assert_window(&ctx);
    }
}
