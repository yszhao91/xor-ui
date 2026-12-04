//! 原文字收集合同：部分字形、图集采样、世界位移及弹层裁剪。
use super::*;
use crate::core::theme::{TextAlign, TextBaseline};

fn draw(ctx: &mut UIRenderContext, overlay: bool) {
    if overlay {
        ctx.draw_text_overlay(
            "A",
            Point::new(10.0, 20.0),
            TextAlign::Left,
            TextBaseline::Top,
            [1.0; 4],
            12.0,
        );
    } else {
        ctx.draw_text(
            "A",
            Point::new(10.0, 20.0),
            TextAlign::Left,
            TextBaseline::Top,
            [1.0; 4],
            12.0,
        );
    }
}
fn context(scale: f32) -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(120, 80, scale, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'A',
        GlyphInfo {
            uv: [0.2, 0.3, 0.4, 0.5],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 12.0,
            height: 18.0,
            is_color: false,
        },
    );
    ctx
}

#[test]
fn popup_clip_escapes_empty_ancestor_and_restores_it_without_affecting_normal_text() {
    let mut ctx = context(2.0);
    ctx.push_clip(Rect::new(90.0, 70.0, 0.0, 0.0));
    let previous = ctx.current_clip();
    ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
        ctx.with_popup_clip(|ctx| {
            assert_eq!(ctx.current_clip(), Some(Rect::new(0.0, 0.0, 120.0, 80.0)));
            draw(ctx, true);
        });
    });
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
    assert_eq!(ctx.current_clip(), previous);
    draw(&mut ctx, false);
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
    ctx.pop_clip();
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0001, "{a} != {b}");
}

#[test]
fn text_clip_crops_quad_and_uv_after_nested_world_transform_at_all_dpi() {
    for scale in [1.0, 1.5, 2.0] {
        let mut ctx = context(scale);
        ctx.push_transform(7.0, 9.0);
        ctx.push_transform(3.0, 2.0);
        draw(&mut ctx, false);
        let original = ctx.text_renderer.data.vertices.clone();
        assert_eq!(original.len(), 4);
        ctx.clear();
        let left = original[0].position[0];
        let top = original[0].position[1];
        let w = original[2].position[0] - left;
        let h = original[2].position[1] - top;
        ctx.push_clip(Rect::new(left - 10.0, top - 11.0, w, h));
        ctx.push_clip(Rect::new(
            left - 10.0 + w / 4.0,
            top - 11.0 + h / 4.0,
            w / 2.0,
            h / 2.0,
        ));
        draw(&mut ctx, false);
        let clipped = &ctx.text_renderer.data.vertices;
        assert_eq!(clipped.len(), 4);
        near(clipped[0].position[0], left + w / 4.0);
        near(clipped[0].position[1], top + h / 4.0);
        near(clipped[2].position[0], left + 3.0 * w / 4.0);
        near(clipped[2].position[1], top + 3.0 * h / 4.0);
        near(clipped[0].uv[0], 0.3);
        near(clipped[0].uv[1], 0.425);
        near(clipped[2].uv[0], 0.5);
        near(clipped[2].uv[1], 0.675);
        assert_eq!(ctx.text_renderer.data.indices, [0, 1, 2, 0, 2, 3]);
    }
}

#[test]
fn overlay_respects_partial_and_empty_clip_without_changing_occlusion_contract() {
    let mut ctx = context(1.0);
    ctx.push_clip(Rect::new(14.0, 22.0, 4.0, 6.0));
    ctx.occlude_text_rect(Rect::new(0.0, 0.0, 100.0, 80.0));
    draw(&mut ctx, false);
    assert!(ctx.text_renderer.data.vertices.is_empty());
    draw(&mut ctx, true);
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
    for vertex in &ctx.text_renderer.data.vertices {
        assert!(
            ctx.current_clip()
                .unwrap()
                .contains(Point::new(vertex.position[0], vertex.position[1]))
        );
    }
    ctx.push_clip(Rect::new(90.0, 70.0, 1.0, 1.0));
    draw(&mut ctx, true);
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
    ctx.pop_clip();
    ctx.pop_clip();
    ctx.clear();
    draw(&mut ctx, true);
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
    near(ctx.text_renderer.data.vertices[0].uv[0], 0.2);
}
