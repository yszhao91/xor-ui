//! 原渲染器的text model tests职责，保持原数据与算法合同。

use super::*;

#[test]
fn text_occlusion_removes_existing_glyphs_only_inside_rect() {
    fn vertex(x: f32, y: f32) -> TextVertex {
        TextVertex {
            position: [x, y],
            color: [0.0, 0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            content: 0.0,
        }
    }

    let mut data = TextRenderData::new();
    data.vertices.extend_from_slice(&[
        vertex(10.0, 10.0),
        vertex(20.0, 10.0),
        vertex(20.0, 20.0),
        vertex(10.0, 20.0),
        vertex(150.0, 10.0),
        vertex(160.0, 10.0),
        vertex(160.0, 20.0),
        vertex(150.0, 20.0),
    ]);
    data.indices
        .extend_from_slice(&[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);

    data.occlude_rect(Rect::new(0.0, 0.0, 40.0, 40.0));

    assert_eq!(data.vertices.len(), 4);
    assert_eq!(data.indices, vec![0, 1, 2, 0, 2, 3]);
    assert_eq!(data.vertices[0].position, [150.0, 10.0]);
}

#[test]
fn text_occlusion_blocks_future_normal_text_but_allows_overlay_text() {
    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'A',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 8.0,
            height: 12.0,
            is_color: false,
        },
    );

    ctx.occlude_text_rect(Rect::new(0.0, 0.0, 48.0, 48.0));
    ctx.draw_text(
        "A",
        Point::new(10.0, 10.0),
        crate::core::theme::TextAlign::Left,
        crate::core::theme::TextBaseline::Top,
        [0.0, 0.0, 0.0, 1.0],
        12.0,
    );
    assert!(ctx.text_renderer.data.vertices.is_empty());

    ctx.draw_text_overlay(
        "A",
        Point::new(10.0, 10.0),
        crate::core::theme::TextAlign::Left,
        crate::core::theme::TextBaseline::Top,
        [0.0, 0.0, 0.0, 1.0],
        12.0,
    );
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);

    ctx.clear();
    ctx.draw_text(
        "A",
        Point::new(10.0, 10.0),
        crate::core::theme::TextAlign::Left,
        crate::core::theme::TextBaseline::Top,
        [0.0, 0.0, 0.0, 1.0],
        12.0,
    );
    assert_eq!(ctx.text_renderer.data.vertices.len(), 4);
}

#[test]
fn repeated_glyphs_keep_their_shaped_run_positions() {
    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'A',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 8.0,
            height: 12.0,
            is_color: false,
        },
    );

    ctx.draw_text(
        "AA",
        Point::new(10.0, 10.0),
        crate::core::theme::TextAlign::Left,
        crate::core::theme::TextBaseline::Top,
        [0.0, 0.0, 0.0, 1.0],
        12.0,
    );

    assert_eq!(ctx.text_renderer.data.vertices.len(), 8);
    let first_x = ctx.text_renderer.data.vertices[0].position[0];
    let second_x = ctx.text_renderer.data.vertices[4].position[0];
    assert!(
        second_x > first_x,
        "cached glyph placement must not overwrite shaped run position"
    );
}

#[test]
fn high_dpi_text_uses_logical_size_and_physical_pixel_alignment() {
    let scale_factor = 1.5;
    let mut ctx =
        UIRenderContext::new_headless_with_scale_factor(120, 80, scale_factor, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'A',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 15.0,
            height: 18.0,
            is_color: false,
        },
    );

    ctx.draw_text(
        "A",
        Point::new(10.2, 10.2),
        crate::core::theme::TextAlign::Left,
        crate::core::theme::TextBaseline::Top,
        [0.0, 0.0, 0.0, 1.0],
        12.0,
    );

    let vertices = &ctx.text_renderer.data.vertices;
    assert_eq!(vertices.len(), 4);
    let logical_width = vertices[1].position[0] - vertices[0].position[0];
    let logical_height = vertices[3].position[1] - vertices[0].position[1];
    assert!((logical_width - 10.0).abs() <= 0.01);
    assert!((logical_height - 12.0).abs() <= 0.01);
    assert!(vertices.iter().all(|vertex| {
        vertex
            .position
            .iter()
            .all(|value| (value * scale_factor - (value * scale_factor).round()).abs() <= 0.01)
    }));
}

#[test]
fn viewport_resize_preserves_font_system_and_updates_dpi() {
    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    let fonts = ctx
        .text_renderer
        .font_system
        .as_ref()
        .expect("font system")
        .clone();
    fonts.shape_text_at_scale("Xor 编辑器", 14.0, 1.0);

    assert!(ctx.resize_viewport(240, 160, 1.5));
    assert_eq!((ctx.width, ctx.height, ctx.scale_factor), (240, 160, 1.5));
    assert_eq!(ctx.rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    assert!(Rc::ptr_eq(
        &fonts,
        ctx.text_renderer.font_system.as_ref().expect("font system")
    ));
    assert!(!ctx.resize_viewport(240, 160, 1.5));
}
