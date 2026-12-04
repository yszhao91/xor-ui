//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn line_progress_renders_track_fill_and_info() {
    let mut progress = Progress::new(ProgressConfig::new(42.0)).size(260.0, 32.0);
    let mut ctx = UIRenderContext::new_headless(320, 80, Theme::light());

    progress.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 2,
        "line progress should render track and filled segment: {fills:?}"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.width - ((260.0 - 48.0) * 0.42)).abs() <= 0.1
            && (entry.rect.height - 8.0).abs() <= 0.01
    }));
}

#[test]
fn percent_is_clamped_before_rendering() {
    assert_eq!(
        Progress::new(ProgressConfig::new(140.0)).normalized_percent(),
        100.0
    );
    assert_eq!(
        Progress::new(ProgressConfig::new(-10.0)).normalized_percent(),
        0.0
    );
}

#[test]
fn circle_progress_renders_arc_vertices() {
    let mut progress = Progress::new(
        ProgressConfig::new(75.0)
            .progress_type(ProgressType::Circle)
            .status(ProgressStatus::Success),
    );
    let mut ctx = UIRenderContext::new_headless(180, 180, Theme::light());

    progress.render(&mut ctx);

    assert!(
        ctx.shape_renderer.vertices.len() > 16,
        "circle progress should render segmented track and value arcs"
    );
}

#[test]
fn dashboard_progress_uses_circular_default_bounds() {
    let progress = Progress::new(
        ProgressConfig::new(50.0)
            .progress_type(ProgressType::Dashboard)
            .show_info(false),
    );
    let bounds = progress.local_bounds();

    assert_eq!(bounds.width, 120.0);
    assert_eq!(bounds.height, 120.0);
    assert_eq!(progress.config.progress_type, ProgressType::Dashboard);
}
