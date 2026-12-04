//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn options() -> Vec<CascaderOption> {
    vec![
        CascaderOption::new("game", "Game").children([
            CascaderOption::new("scene", "Scene").children([
                CascaderOption::new("sample", "SampleScene"),
                CascaderOption::new("test", "TestScene"),
            ]),
            CascaderOption::new("asset", "Asset"),
        ]),
        CascaderOption::new("editor", "Editor").children([
            CascaderOption::new("panel", "Panel"),
            CascaderOption::new("dock", "Dock").disabled(true),
        ]),
        CascaderOption::new("disabled", "Disabled").disabled(true),
    ]
}

fn cascader() -> Cascader {
    Cascader::new(options()).allow_clear(true)
}

#[test]
fn cascader_renders_control_background() {
    let mut cascader = cascader();
    let mut ctx = UIRenderContext::new_headless(260, 80, Theme::light());

    Component::render(&mut cascader, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.width >= DEFAULT_WIDTH)
    );
}

#[test]
fn open_cascader_renders_layered_multi_column_popup() {
    let mut cascader = cascader().open(true);
    cascader.active_path = vec![0, 0];
    let mut ctx = UIRenderContext::new_headless(640, 260, Theme::light());

    Component::render(&mut cascader, &mut ctx);

    assert!(ctx.has_render_layer(crate::core::RenderLayer::POPOVER));
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.width >= COLUMN_WIDTH * 3.0)
    );
}

#[test]
fn clicking_parent_expands_and_leaf_selects_path() {
    let mut cascader = cascader().open(true);
    let root_game = cascader.option_rect(0, 0);

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(root_game.x + 4.0, root_game.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert!(cascader.is_open);
    assert_eq!(cascader.active_path, vec![0]);

    let scene = cascader.option_rect(1, 0);
    Component::handle_event(
        &mut cascader,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(scene.x + 4.0, scene.y + 4.0)),
    );
    assert_eq!(cascader.active_path, vec![0, 0]);

    let sample = cascader.option_rect(2, 0);
    Component::handle_event(
        &mut cascader,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(sample.x + 4.0, sample.y + 4.0)),
    );

    assert!(!cascader.is_open);
    assert_eq!(cascader.values(), vec!["game", "scene", "sample"]);
    assert_eq!(
        cascader.take_changed_values(),
        Some(vec![
            "game".to_string(),
            "scene".to_string(),
            "sample".to_string()
        ])
    );
}

#[test]
fn disabled_option_does_not_select() {
    let mut cascader = cascader().open(true);
    let disabled = cascader.option_rect(0, 2);

    Component::handle_event(
        &mut cascader,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(disabled.x + 4.0, disabled.y + 4.0)),
    );

    assert!(cascader.selected_path.is_empty());
    assert_eq!(cascader.changed_values(), None);
}

#[test]
fn outside_click_closes_popup() {
    let mut runtime = crate::core::UiRuntime::new(cascader());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(720.0, 420.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn clear_button_resets_selection() {
    let mut cascader = cascader();
    cascader.selected_path = vec![0, 0, 0];
    cascader.state = CascaderState::Hover;
    let clear = cascader.clear_rect();

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(clear.x + 2.0, clear.y + 2.0))
        ),
        EventPropagation::Stop
    );
    assert!(cascader.selected_path.is_empty());
    assert_eq!(cascader.take_changed_values(), Some(Vec::new()));
}

#[test]
fn keyboard_navigation_expands_and_selects_leaf() {
    let mut cascader = cascader();

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter)
        ),
        EventPropagation::Stop
    );
    assert!(cascader.is_open);
    assert_eq!(cascader.hovered_option(), Some((0, 0)));

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Right)
        ),
        EventPropagation::Stop
    );
    assert_eq!(cascader.hovered_option(), Some((1, 0)));

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Right)
        ),
        EventPropagation::Stop
    );
    assert_eq!(cascader.hovered_option(), Some((2, 0)));

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter)
        ),
        EventPropagation::Stop
    );
    assert_eq!(cascader.values(), vec!["game", "scene", "sample"]);
    assert!(!cascader.is_open);
}

#[test]
fn tab_closes_popup_without_consuming_focus_change() {
    let mut runtime = crate::core::UiRuntime::new(cascader());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn world_coordinates_are_transformed_for_clicks() {
    let mut cascader = cascader().open(true).position(20.0, 30.0);
    cascader.update_transform(&Transform2D::translate(100.0, 200.0));
    let game = cascader.option_rect(0, 0);

    assert_eq!(
        Component::handle_event(
            &mut cascader,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + game.x + 4.0, 230.0 + game.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(cascader.active_path, vec![0]);
}

#[test]
fn empty_options_render_empty_popup() {
    let mut cascader = Cascader::new(Vec::new()).open(true);
    let mut ctx = UIRenderContext::new_headless(260, 120, Theme::light());

    Component::render(&mut cascader, &mut ctx);

    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
    assert!(ctx.has_render_layer(crate::core::RenderLayer::POPOVER));
}
