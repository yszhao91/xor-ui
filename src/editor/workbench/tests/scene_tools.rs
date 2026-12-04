//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::core::Theme;

#[test]
fn editor_workbench_scene_click_updates_shared_entity_selection() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let scene = workbench
        .dock_layout
        .panel_rect("scene")
        .expect("scene panel rect");
    let content = EditorWorkbench::dock_content_rect(scene);
    let (_, frame) = workbench.read_state(|state| {
        EditorWorkbench::scene_entity_frames(content, &state.entities, state)
            .into_iter()
            .find(|(entity, _)| entity.id == "directional_light")
            .expect("directional light scene frame")
    });

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            frame.x + frame.width / 2.0,
            frame.y + frame.height / 2.0
        ))),
        EventPropagation::Stop
    );

    let state = workbench.state_snapshot();
    assert_eq!(state.selected_entity_id, "directional_light");
    assert_eq!(
        EditorWorkbench::selected_entity(&state).label,
        "DirectionalLight"
    );
}

#[test]
fn unbound_modified_letter_does_not_switch_scene_tool() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    let scene_tool_before = workbench.scene_tool();
    assert_eq!(
        workbench.handle_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::A,
            event_type: KeyboardEventType::Down,
            ctrl: true,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        })),
        EventPropagation::Continue
    );
    assert_eq!(workbench.scene_tool(), scene_tool_before);
}

#[test]
fn editor_workbench_toolbar_and_shortcuts_change_scene_tool() {
    let mut workbench = reference_toolbar_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    workbench.synchronize_toolbar_model();
    let rect_button = workbench
        .toolbar_item_rect("rect")
        .expect("rect toolbar button");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            rect_button.x + 8.0,
            rect_button.y + 8.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, SceneToolMode::Rect);

    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::W)),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, SceneToolMode::Move);

    assert_eq!(
        workbench.handle_event(&UiEvent::Text(crate::TextEvent::new("l"))),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, SceneToolMode::Line);
}

#[test]
fn editor_workbench_toolbar_hover_renders_tooltip_and_escape_clears_it() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    workbench.synchronize_toolbar_model();
    let rotate_button = workbench
        .toolbar_item_rect("rotate")
        .expect("rotate toolbar button");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(Point::new(
            rotate_button.x + 8.0,
            rotate_button.y + 8.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().hovered_toolbar_key,
        Some("rotate".to_string())
    );

    let mut ctx = UIRenderContext::new_headless(980, 640, Theme::light());
    workbench.render(&mut ctx);
    assert!(
        ctx.shape_renderer.debug_fill_rects().iter().any(|entry| {
            (entry.rect.height - 30.0).abs() <= 0.01
                && entry.rect.y > workbench.toolbar_rect().y + workbench.toolbar_rect().height
        }),
        "toolbar tooltip popup should render below the toolbar"
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Escape)),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().hovered_toolbar_key, None);
}

#[test]
fn escape_returns_active_scene_tool_to_edit_mode_default_first() {
    let mut workbench = reference_workbench(980.0, 640.0);
    let default_tool = workbench.with_state(|state| {
        let active_mode = state.scene_edit_modes.active().clone();
        state
            .scene_edit_mode_registry
            .get(&active_mode)
            .expect("active edit mode descriptor")
            .default_scene_tool()
    });
    workbench.with_state(|state| state.set_scene_tool(SceneToolMode::Rect));

    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Escape)),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, default_tool);
    assert!(workbench.take_host_commands().is_empty());
}
