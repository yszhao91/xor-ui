use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::renderer::GlyphInfo;
use crate::core::transform::Transform2D;

#[path = "text_style.rs"]
mod text_style;

#[test]
fn styled_surface_renders_background_and_border_from_style_props() {
    let mut surface = StyledSurface::from_rect(Rect::new(10.0, 14.0, 80.0, 32.0)).style(
        StyleProps::new()
            .background([0.2, 0.3, 0.4, 1.0])
            .border_color([0.9, 0.8, 0.7, 1.0])
            .border_width(1.5)
            .border_radius(4.0),
    );
    surface.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    Component::render(&mut surface, &mut ctx);

    assert!(ctx.shape_renderer.debug_fill_rects().iter().any(|entry| {
        (entry.rect.x - 10.0).abs() <= 0.01
            && (entry.rect.y - 14.0).abs() <= 0.01
            && (entry.rect.width - 80.0).abs() <= 0.01
            && (entry.rect.height - 32.0).abs() <= 0.01
    }));
}

#[test]
fn styled_text_uses_size_padding_and_text_style() {
    let mut text = StyledText::new("Label").position(20.0, 30.0).style(
        StyleProps::new()
            .size(70.0, 18.0)
            .padding_vh(2.0, 4.0)
            .background([0.1, 0.1, 0.1, 0.2])
            .color([0.8, 0.2, 0.2, 1.0])
            .font_size(12.0),
    );
    text.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    Component::render(&mut text, &mut ctx);

    assert!(ctx.shape_renderer.debug_fill_rects().iter().any(|entry| {
        (entry.rect.x - 20.0).abs() <= 0.01
            && (entry.rect.y - 30.0).abs() <= 0.01
            && (entry.rect.width - 70.0).abs() <= 0.01
            && (entry.rect.height - 18.0).abs() <= 0.01
    }));
}

#[test]
fn styled_icon_uses_style_size_and_bounds() {
    let mut icon = StyledIcon::new(SemanticIcon::Settings, 14.0)
        .position(12.0, 18.0)
        .style(
            StyleProps::new()
                .size(18.0, 18.0)
                .color([0.2, 0.7, 0.9, 1.0]),
        );
    icon.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(80, 60, Theme::light());
    Component::render(&mut icon, &mut ctx);

    let bounds = icon.local_bounds();
    assert!((bounds.width - 18.0).abs() <= 0.01);
    assert!((bounds.height - 18.0).abs() <= 0.01);
}

#[test]
fn styled_text_overlay_ignores_text_occlusion() {
    let mut text = StyledText::new("A")
        .position(10.0, 10.0)
        .overlay(true)
        .style(StyleProps::new().font_size(12.0));
    text.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(80, 60, Theme::light());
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
    ctx.occlude_text_rect(Rect::new(0.0, 0.0, 40.0, 40.0));
    Component::render(&mut text, &mut ctx);

    assert!(!ctx.text_renderer.data.vertices.is_empty());
}

#[test]
fn styled_surface_honors_display_none_and_opacity() {
    let mut hidden = StyledSurface::from_rect(Rect::new(8.0, 8.0, 40.0, 20.0)).style(
        StyleProps::new()
            .background([0.2, 0.3, 0.4, 1.0])
            .display(crate::core::style_props::Display::None),
    );
    hidden.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(80, 60, Theme::light());
    Component::render(&mut hidden, &mut ctx);
    assert!(ctx.shape_renderer.debug_fill_rects().is_empty());

    let mut translucent = StyledSurface::from_rect(Rect::new(8.0, 8.0, 40.0, 20.0)).style(
        StyleProps::new()
            .background([0.2, 0.3, 0.4, 1.0])
            .opacity(0.35),
    );
    translucent.update_transform(&Transform2D::identity());
    Component::render(&mut translucent, &mut ctx);

    let fill = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .find(|entry| (entry.rect.x - 8.0).abs() <= 0.01)
        .expect("expected translucent fill");
    assert_eq!(fill.color, [0.2, 0.3, 0.4, 0.35]);
}

#[test]
fn styled_text_uses_css_like_alignment_transform_and_decoration() {
    let mut text = StyledText::new("fps").position(10.0, 12.0).style(
        StyleProps::new()
            .size(80.0, 24.0)
            .padding_vh(2.0, 4.0)
            .color([0.8, 0.2, 0.2, 1.0])
            .text_align(TextAlign::Center)
            .text_transform(TextTransform::Uppercase)
            .text_decoration(TextDecoration::Underline)
            .font_size(12.0),
    );
    text.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'F',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 8.0,
            height: 12.0,
            is_color: false,
        },
    );
    ctx.text_renderer.insert_test_glyph(
        'P',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 8.0,
            height: 12.0,
            is_color: false,
        },
    );
    ctx.text_renderer.insert_test_glyph(
        'S',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 8.0,
            height: 12.0,
            is_color: false,
        },
    );

    Component::render(&mut text, &mut ctx);

    assert_eq!(ctx.text_renderer.data.vertices.len(), 12);
    assert_eq!(ctx.shape_renderer.vertices.len(), 4);
}

#[test]
fn bounded_styled_label_clips_half_glyph_and_preserves_middle_baseline() {
    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());
    ctx.text_renderer.insert_test_glyph(
        'A',
        GlyphInfo {
            uv: [0.0, 0.0, 0.1, 0.1],
            offset_x: 0.0,
            offset_y: 0.0,
            width: 12.0,
            height: 12.0,
            is_color: false,
        },
    );
    let mut label = StyledText::new("AAAA")
        .position(20.0, 30.0)
        .baseline(TextBaseline::Middle)
        .style(StyleProps::new().size(7.0, 18.0).font_size(12.0));
    label.update_transform(&Transform2D::identity());
    Component::render(&mut label, &mut ctx);
    assert!(!ctx.text_renderer.data.vertices.is_empty());
    for vertex in &ctx.text_renderer.data.vertices {
        assert!((20.0..=27.0).contains(&vertex.position[0]));
        assert!((30.0..=48.0).contains(&vertex.position[1]));
    }
    assert!(ctx.current_clip().is_none());
}
