//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn result_renders_surface_status_backdrop_and_icon() {
    let mut result = Result::success("Saved")
        .sub_title("Scene persisted")
        .size(360.0, 220.0);
    let mut ctx = UIRenderContext::new_headless(420, 260, Theme::light());

    result.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 2,
        "result should render a panel background and status artwork: {fills:?}"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.x - 0.0).abs() <= 0.01
            && (entry.rect.y - 0.0).abs() <= 0.01
            && (entry.rect.width - 360.0).abs() <= 0.01
            && (entry.rect.height - 220.0).abs() <= 0.01
    }));
    assert_eq!(result.status_icon(), Some(SemanticIcon::Success));
}

#[test]
fn result_status_maps_error_to_failure_icon() {
    let result = Result::error("Failed");

    assert_eq!(result.status_icon(), Some(SemanticIcon::Failure));
    assert_eq!(result.status_code(), None);
}

#[test]
fn result_forbidden_renders_code_status() {
    let mut result = Result::forbidden("").size(320.0, 200.0);
    let mut ctx = UIRenderContext::new_headless(380, 240, Theme::light());

    result.render(&mut ctx);

    assert_eq!(result.status_icon(), None);
    assert_eq!(result.status_code(), Some("403"));
    assert_eq!(result.display_title(), "无权限");
    assert!(
        ctx.shape_renderer.debug_fill_rects().len() >= 2,
        "forbidden result should still render panel and code backdrop"
    );
}
