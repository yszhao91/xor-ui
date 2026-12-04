//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::PropertyGridValue;

#[test]
fn editor_inspector_edits_properties_and_adds_components_through_property_grid() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let inspector = workbench
        .dock_layout
        .panel_rect("inspector")
        .expect("inspector panel rect");
    let content = EditorWorkbench::dock_content_rect(inspector);

    assert_eq!(
        workbench
            .state_snapshot()
            .selected_property("position")
            .cloned(),
        Some(PropertyGridValue::Vector(vec![12.0, 1.5, -4.0]))
    );

    let position_field = workbench
        .inspector_property_field_world_rect("position")
        .expect("position field");
    let first_axis = workbench.read_state(|state| {
        crate::general::property_grid::test_geometry::vector_axis_world_rect(
            state.selected_inspector().property_grid(),
            "position",
            0,
        )
    });
    let position_axis = Point::new(
        first_axis.x + first_axis.width / 2.0,
        first_axis.y + first_axis.height / 2.0,
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(position_axis)),
        EventPropagation::Stop,
        "position_field={position_field:?}, content={content:?}, toolbar={:?}",
        workbench.toolbar_rect()
    );
    assert_eq!(
        workbench.read_state(|state| {
            state
                .selected_inspector()
                .property_grid()
                .hovered_key()
                .map(str::to_string)
        }),
        Some("position".to_string())
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(position_axis)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Backspace)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Backspace)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::Text(xor_ui::TextEvent::new("12.1"))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Enter)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench
            .state_snapshot()
            .selected_property("position")
            .cloned(),
        Some(PropertyGridValue::Vector(vec![12.1, 1.5, -4.0]))
    );
    assert_eq!(
        workbench.state_snapshot().console.last_command(),
        Some("inspector:player/position=12.1, 1.5, -4")
    );

    let mesh_visible_field = workbench
        .inspector_property_field_world_rect("mesh_visible")
        .expect("mesh visibility field");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            mesh_visible_field.x + mesh_visible_field.width / 2.0,
            mesh_visible_field.y + mesh_visible_field.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench
            .state_snapshot()
            .selected_property("mesh_visible")
            .cloned(),
        Some(PropertyGridValue::Bool(false))
    );

    let add = panels::inspector::add_component_rect(content);
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            add.x + 20.0,
            add.y + add.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert!(workbench.picker.is_open());
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Enter)),
        EventPropagation::Stop
    );
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "inspector/add_component");
    assert!(commands[0].payload.as_deref().is_some_and(|payload| {
        payload.contains("\"component_id\"") && payload.contains("\"entity_ids\":[\"player\"]")
    }));
}

#[test]
fn editor_workbench_inspector_wheel_never_reaches_scene_canvas() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let inspector = workbench
        .dock_layout
        .panel_rect("inspector")
        .expect("inspector panel rect");
    let point = Point::new(
        inspector.x + inspector.width / 2.0,
        inspector.y + inspector.height / 2.0,
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::Wheel(crate::core::WheelEvent {
            modifiers: Default::default(),
            delta_x: 0.0,
            delta_y: -48.0,
            wheel_type: crate::core::WheelType::Pixel,
            position: point,
        })),
        EventPropagation::Stop,
        "Inspector 内的滚轮必须由停靠面板消费，不能穿透到场景 Canvas"
    );
}

#[test]
fn editor_workbench_space_does_not_toggle_play_mode_when_inspector_is_text_editing() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let inspector = workbench
        .dock_layout
        .panel_rect("inspector")
        .expect("inspector panel rect");
    let content = EditorWorkbench::dock_content_rect(inspector);
    let properties = panels::inspector::property_grid_rect(content);
    let search = Point::new(properties.x + 16.0, properties.y + 16.0);
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(search)),
        EventPropagation::Stop
    );
    assert!(workbench.read_state(|state| state.selected_inspector().text_input_is_active()));

    let play_mode_before = workbench.state_snapshot().play_mode;
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Space)),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().play_mode, play_mode_before);

    assert_eq!(
        workbench.handle_event(&UiEvent::Text(xor_ui::TextEvent::new(" "))),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().play_mode, play_mode_before);
}

#[test]
fn requested_inspector_edit_survives_canvas_click_and_captures_keyboard_input() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    workbench.with_state(|state| {
        state.project_search.focused = true;
        state.console_input.focused = true;
        state.output_log_search.focused = true;
    });
    workbench.request_inspector_property_edit("position");
    let canvas_point = Point::new(600.0, 360.0);
    let mut ctx = xor_ui::core::EventCtx::default();
    assert_eq!(
        workbench.dispatch_inspector_event(&mut ctx, &UiEvent::pointer_click(canvas_point),),
        EventPropagation::Continue
    );
    assert!(workbench.read_state(|state| state.selected_inspector().text_input_is_active()));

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
        EventPropagation::Stop
    );
    assert!(workbench.read_state(|state| state.selected_inspector().text_input_is_active()));
    assert_eq!(workbench.scene_tool(), scene_tool_before);

    assert_eq!(
        workbench.handle_event(&UiEvent::Text(xor_ui::TextEvent::new("2.5"))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Enter)),
        EventPropagation::Stop
    );
    assert!(
        !workbench.read_state(|state| state.selected_inspector().text_input_is_active()),
        "property edit error: {:?}",
        workbench.read_state(|state| {
            state
                .selected_inspector()
                .property_grid()
                .last_error()
                .map(str::to_string)
        })
    );
    assert!(workbench.take_inspector_update().is_some());
}
