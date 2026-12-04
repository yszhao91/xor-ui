//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn skeleton_renders_surface_avatar_title_rows_and_active_highlights() {
    let mut skeleton = Skeleton::new(
        SkeletonConfig::new()
            .active(true)
            .avatar(true)
            .paragraph_rows(2),
    )
    .size(300.0, 130.0);
    let mut ctx = UIRenderContext::new_headless(340, 180, Theme::light());

    skeleton.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 8,
        "active skeleton should render surface, placeholders and highlights: {fills:?}"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.x - 0.0).abs() <= 0.01
            && (entry.rect.y - 0.0).abs() <= 0.01
            && (entry.rect.width - 300.0).abs() <= 0.01
            && (entry.rect.height - 130.0).abs() <= 0.01
    }));
}

#[test]
fn skeleton_title_only_keeps_stable_bounds() {
    let skeleton = Skeleton::new(
        SkeletonConfig::new()
            .paragraph(false)
            .title(true)
            .avatar(false),
    )
    .size(180.0, 64.0);

    let bounds = skeleton.local_bounds();
    assert_eq!(bounds.width, 180.0);
    assert_eq!(bounds.height, 64.0);
}

#[test]
fn skeleton_button_shape_controls_surface_bounds() {
    let mut button = SkeletonButton::new(Size::Large, SkeletonButtonShape::Circle).active(true);
    let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

    button.render(&mut ctx);

    let bounds = button.local_bounds();
    assert_eq!(bounds.width, bounds.height);
    assert!(
        ctx.shape_renderer.debug_fill_rects().len() >= 2,
        "active button skeleton should render base and highlight"
    );
}

#[test]
fn skeleton_paragraph_resolves_percent_widths() {
    let mut paragraph =
        SkeletonParagraph::new(2).widths(vec!["100%".to_string(), "50%".to_string()]);
    let mut ctx = UIRenderContext::new_headless(300, 80, Theme::light());

    paragraph.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert_eq!(fills[0].rect.width, 240.0);
    assert_eq!(fills[1].rect.width, 120.0);
}

#[test]
fn skeleton_image_renders_placeholder_and_artwork() {
    let mut image = SkeletonImage::new(Size::Small);
    let mut ctx = UIRenderContext::new_headless(100, 100, Theme::light());

    image.render(&mut ctx);

    assert!(
        ctx.shape_renderer.debug_fill_rects().len() >= 3,
        "image skeleton should include a background and icon marks"
    );
    assert_eq!(image.local_bounds().width, 64.0);
}
