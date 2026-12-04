//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn timeline_renders_surface_axis_dots_and_items() {
    let mut timeline = Timeline::new(TimelineConfig::new()).items([
        TimelineItem::new("Boot")
            .color("green")
            .content("Scene ready"),
        TimelineItem::new("Import")
            .color("blue")
            .content("player.mesh"),
    ]);
    let mut ctx = UIRenderContext::new_headless(480, 200, Theme::light());

    timeline.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 3,
        "timeline should render background and dot fills: {fills:?}"
    );
    assert!(
        ctx.shape_renderer.vertices.len() > 8,
        "timeline should draw vertical axis lines"
    );
    assert_eq!(
        timeline.local_bounds().height,
        PADDING_Y * 2.0 + ITEM_HEIGHT * 2.0
    );
}

#[test]
fn timeline_pending_adds_extra_row() {
    let timeline =
        Timeline::new(TimelineConfig::new().pending(true)).item(TimelineItem::new("Saved"));

    assert_eq!(timeline.total_items(), 2);
    assert_eq!(
        timeline.local_bounds().height,
        PADDING_Y * 2.0 + ITEM_HEIGHT * 2.0
    );
}

#[test]
fn timeline_alternate_switches_sides() {
    let timeline = Timeline::new(TimelineConfig::new().mode(TimelineMode::Alternate))
        .items([TimelineItem::new("A"), TimelineItem::new("B")]);

    assert_eq!(timeline.item_side(0), TimelineSide::Right);
    assert_eq!(timeline.item_side(1), TimelineSide::Left);
}

#[test]
fn empty_timeline_renders_empty_surface() {
    let mut timeline = Timeline::default();
    let mut ctx = UIRenderContext::new_headless(480, 120, Theme::light());

    timeline.render(&mut ctx);

    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
    assert_eq!(
        timeline.local_bounds().height,
        PADDING_Y * 2.0 + ITEM_HEIGHT
    );
}
