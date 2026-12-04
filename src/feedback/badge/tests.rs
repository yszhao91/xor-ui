//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn badge_hides_zero_without_show_zero() {
    let mut badge = Badge::count(0);
    let mut ctx = UIRenderContext::new_headless(80, 40, Theme::light());

    badge.render(&mut ctx);

    assert!(ctx.shape_renderer.debug_fill_rects().is_empty());
    assert_eq!(badge.local_bounds().width, 0.0);
    assert_eq!(badge.display_text(), None);
}

#[test]
fn badge_renders_count_pill_and_overflow_text() {
    let mut badge = Badge::count(108).overflow_count(99);
    let mut ctx = UIRenderContext::new_headless(120, 40, Theme::light());

    badge.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert_eq!(badge.display_text().as_deref(), Some("99+"));
    assert!(!fills.is_empty());
    assert!(fills[0].rect.width >= COUNT_MIN_WIDTH);
    assert_eq!(fills[0].rect.height, COUNT_HEIGHT);
}

#[test]
fn badge_dot_renders_small_surface() {
    let mut badge = Badge::dot();
    let mut ctx = UIRenderContext::new_headless(40, 40, Theme::light());

    badge.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0].rect.width, DOT_SIZE);
    assert_eq!(fills[0].rect.height, DOT_SIZE);
}

#[test]
fn badge_status_renders_dot_and_stable_label_bounds() {
    let mut badge = Badge::status(BadgeStatus::Processing, "Running");
    let mut ctx = UIRenderContext::new_headless(160, 40, Theme::light());

    badge.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(!fills.is_empty());
    assert!(badge.local_bounds().width > STATUS_DOT_SIZE);
    assert_eq!(badge.config.status, Some(BadgeStatus::Processing));
}

#[test]
fn badge_explicit_size_controls_local_bounds() {
    let mut badge = Badge::count(7).size(32.0, 24.0);
    let mut ctx = UIRenderContext::new_headless(80, 40, Theme::light());

    badge.render(&mut ctx);

    let bounds = badge.local_bounds();
    assert_eq!(bounds.width, 32.0);
    assert_eq!(bounds.height, 24.0);
    assert_eq!(ctx.shape_renderer.debug_fill_rects()[0].rect.width, 32.0);
}
