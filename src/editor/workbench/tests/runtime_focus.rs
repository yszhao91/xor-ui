//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::core::UiRuntime;

#[test]
fn editor_canvas_and_console_participate_in_runtime_focus_discovery() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.layout();
    let scene_canvas_id = workbench
        .scene_canvas
        .lock()
        .expect("scene canvas lock poisoned")
        .component_id();
    let game_canvas_id = workbench
        .game_canvas
        .lock()
        .expect("game canvas lock poisoned")
        .component_id();
    // 可见主工具栏已沿原Toolbar开放一个Tab停靠点，不能把合法新增身份当重复登记。
    let toolbar_id = workbench.toolbar.focus_id();
    assert_eq!(
        workbench.toolbar.focus_registration().map(|entry| entry.id),
        Some(toolbar_id)
    );
    let (
        project_search_id,
        project_directory_id,
        hierarchy_search_id,
        console_input_id,
        output_log_search_id,
        ai_input_id,
    ) = {
        let state = workbench
            .state
            .lock()
            .expect("editor workbench state poisoned");
        (
            state.project_search.id(),
            state.project_directory.id(),
            state.hierarchy_search.id(),
            state.console_input.id(),
            state.output_log_search.id(),
            state.ai_input.id(),
        )
    };
    let mut focusable_children = Vec::new();

    workbench.visit_children_mut(&mut |child| {
        if let Some(registration) = child.focus_registration() {
            focusable_children.push(registration.id);
        }
    });

    assert_eq!(
        focusable_children,
        vec![
            scene_canvas_id,
            game_canvas_id,
            toolbar_id,
            project_search_id,
            project_directory_id,
            hierarchy_search_id,
        ]
    );
    for hidden in [console_input_id, output_log_search_id, ai_input_id] {
        assert!(
            !focusable_children.contains(&hidden),
            "隐藏面板不能占用 Tab 停靠点"
        );
    }
    workbench.dock_layout.activate_tab_by_key("console");
    workbench.dock_layout.layout();
    focusable_children.clear();
    workbench.visit_children_mut(&mut |child| {
        if let Some(registration) = child.focus_registration() {
            focusable_children.push(registration.id);
        }
    });
    assert!(
        focusable_children.contains(&console_input_id),
        "控制台显示后恢复原输入身份"
    );
    assert!(!focusable_children.contains(&project_search_id));
    assert_eq!(
        focusable_children,
        vec![
            scene_canvas_id,
            game_canvas_id,
            toolbar_id,
            hierarchy_search_id,
            console_input_id,
        ],
        "激活原Console只替换原项目输入，场景/主工具栏及层级的精确顺序不变"
    );
}

#[test]
fn editor_asset_drag_submits_scene_drop_action_through_runtime() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let project = EditorWorkbench::dock_content_rect(
        workbench
            .dock_layout
            .panel_rect("project")
            .expect("project panel"),
    );
    let scene = workbench.read_state(|state| {
        EditorWorkbench::scene_viewport_rect(
            EditorWorkbench::dock_content_rect(
                workbench
                    .dock_layout
                    .panel_rect("scene")
                    .expect("scene panel"),
            ),
            state,
        )
    });
    let tile = EditorWorkbench::project_asset_tiles(project, &workbench.state_snapshot())[0].1;
    let start = Point::new(tile.x + 12.0, tile.y + 12.0);
    let drop_point = Point::new(scene.x + scene.width * 0.7, scene.y + scene.height * 0.4);
    let mut runtime = UiRuntime::new(workbench);

    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::pointer_move(drop_point));
    let outcome = runtime.dispatch_event(&UiEvent::pointer_up(drop_point));

    assert!(
        outcome
            .application_actions
            .iter()
            .any(|action| action.name == EDITOR_ASSET_DROP_ACTION)
    );
}

#[test]
fn editor_workbench_persists_virtualized_panel_hover_and_clears_it_on_leave() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let hierarchy = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let tree =
        workbench.read_state(|state| EditorWorkbench::hierarchy_tree_for_state(content, state));
    let terrain = tree
        .row_rect_for_key("terrain_chunk_00")
        .expect("terrain hierarchy row");
    let mut runtime = UiRuntime::new(workbench);

    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        terrain.x + terrain.width * 0.5,
        terrain.y + terrain.height * 0.5,
    )));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .expect("editor root");
    assert_eq!(
        workbench.state_snapshot().hovered_entity_id.as_deref(),
        Some("terrain_chunk_00")
    );

    runtime.dispatch_event(&UiEvent::pointer_leave());
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .expect("editor root");
    assert_eq!(workbench.state_snapshot().hovered_entity_id, None);
}

#[test]
fn transformed_scene_canvas_keeps_capture_and_selects_in_world_coordinates() {
    let offset = Point::new(120.0, 200.0);
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.transform_mut().set_position(offset.x, offset.y);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let scene = workbench.dock_layout.panel_rect("scene").unwrap();
    let content = EditorWorkbench::dock_content_rect(scene);
    let frames = workbench
        .read_state(|state| EditorWorkbench::scene_entity_frames(content, &state.entities, state));
    let candidate = frames
        .iter()
        .find(|(entity, _)| entity.id == "terrain_chunk_00")
        .expect("terrain scene frame")
        .1;
    let local = Point::new(
        candidate.x + candidate.width * 0.5,
        candidate.y + candidate.height * 0.5,
    );
    let expected = frames
        .iter()
        .rev()
        .find(|(_, frame)| frame.contains(local))
        .map(|(entity, _)| entity.id.clone())
        .expect("topmost scene entity");
    let world = Point::new(local.x + offset.x, local.y + offset.y);
    let mut runtime = UiRuntime::new(workbench);

    let down = runtime.dispatch_event(&UiEvent::pointer_down(world));
    assert!(down.pointer_capture.is_some());
    let clicked = runtime.dispatch_event(&UiEvent::pointer_click(world));
    assert_eq!(clicked.pointer_capture, None);

    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .expect("editor root");
    assert_eq!(workbench.state_snapshot().selected_entity_id, expected);
}
