//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

fn sample_collapse() -> Collapse {
    Collapse::new(CollapseConfig::new().bordered(true)).panels([
        CollapsePanel::new("transform", "Transform").content("Position, rotation, scale"),
        CollapsePanel::new("components", "Components").content("Mesh, script, collider"),
        CollapsePanel::new("locked", "Locked").disabled(true),
    ])
}

#[test]
fn collapse_renders_bordered_headers_and_active_content() {
    let mut collapse = sample_collapse().active_keys(["transform"]);
    let mut ctx = UIRenderContext::new_headless(420, 240, Theme::light());

    collapse.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 5,
        "collapse should render panel surface, headers, content and dividers: {fills:?}"
    );
    assert_eq!(
        collapse.local_bounds().height,
        HEADER_HEIGHT * 3.0 + CONTENT_HEIGHT
    );
}

#[test]
fn collapse_click_toggles_panel() {
    let mut collapse = sample_collapse();

    assert_eq!(
        Component::handle_event(
            &mut collapse,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(24.0, 20.0))
        ),
        EventPropagation::Stop
    );
    assert!(collapse.is_active("transform"));
    assert_eq!(
        Component::handle_event(
            &mut collapse,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(24.0, 20.0))
        ),
        EventPropagation::Stop
    );
    assert!(!collapse.is_active("transform"));
}

#[test]
fn collapse_accordion_keeps_single_active_panel() {
    let mut collapse = Collapse::new(CollapseConfig::new().accordion(true))
        .panels([CollapsePanel::new("a", "A"), CollapsePanel::new("b", "B")]);

    collapse.toggle("a");
    collapse.toggle("b");

    assert!(!collapse.is_active("a"));
    assert!(collapse.is_active("b"));
    assert_eq!(collapse.active_keys.len(), 1);
}

#[test]
fn collapse_disabled_panel_does_not_toggle_or_hover() {
    let mut collapse = sample_collapse();
    let y = HEADER_HEIGHT * 2.0 + 10.0;

    assert_eq!(
        Component::handle_event(
            &mut collapse,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(24.0, y))
        ),
        EventPropagation::Stop
    );
    assert_eq!(collapse.hovered_key(), None);
    assert_eq!(
        Component::handle_event(
            &mut collapse,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(24.0, y))
        ),
        EventPropagation::Stop
    );
    assert!(!collapse.is_active("locked"));
}

#[test]
fn collapse_empty_state_keeps_stable_bounds() {
    let collapse = Collapse::new(CollapseConfig::new());

    assert_eq!(collapse.local_bounds().height, HEADER_HEIGHT);
}
