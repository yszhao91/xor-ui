//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};

#[test]
fn editor_workbench_pointer_from_menu_to_hierarchy_never_hovers_inspector() {
    let mut workbench = reference_menu_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench.with_state(|state| state.project_search.focused = true);

    let menu_bar = menu_root_rect(&mut workbench, "file");
    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        menu_bar.x + menu_bar.width / 2.0,
        menu_bar.y + menu_bar.height / 2.0,
    )));

    let hierarchy = workbench
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy panel");
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        content.x + content.width / 2.0,
        content.y + content.height * 0.72,
    )));

    let (hovered, active) = workbench.read_state(|state| {
        let grid = state.selected_inspector().property_grid();
        (
            grid.hovered_key().map(str::to_string),
            grid.active_key().map(str::to_string),
        )
    });
    assert_eq!(
        hovered, None,
        "只经过菜单和层级面板不能激活 Inspector hover"
    );
    assert_eq!(active, None, "只经过菜单和层级面板不能激活 Inspector field");
}

#[test]
fn editor_workbench_clears_inspector_hover_before_menu_consumes_move() {
    let mut workbench = reference_menu_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let position_field = workbench
        .inspector_property_field_world_rect("position")
        .expect("position field");
    let first_property = Point::new(
        position_field.x + 8.0,
        position_field.y + position_field.height / 2.0,
    );
    let _ = workbench.handle_event(&UiEvent::pointer_move(first_property));
    assert!(workbench.read_state(|state| {
        state
            .selected_inspector()
            .property_grid()
            .hovered_key()
            .is_some()
    }));

    let menu_bar = menu_root_rect(&mut workbench, "file");
    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        menu_bar.x + menu_bar.width / 2.0,
        menu_bar.y + menu_bar.height / 2.0,
    )));

    assert!(workbench.read_state(|state| {
        state
            .selected_inspector()
            .property_grid()
            .hovered_key()
            .is_none()
    }));
}

#[test]
fn editor_workbench_clears_panel_hover_when_opening_menu() {
    let mut workbench = reference_menu_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let hierarchy = workbench
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy panel rect");
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let tree =
        workbench.read_state(|state| EditorWorkbench::hierarchy_tree_for_state(content, state));
    let terrain = tree
        .row_rect_for_key("terrain_chunk_00")
        .expect("terrain hierarchy row");
    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        terrain.x + terrain.width * 0.5,
        terrain.y + terrain.height * 0.5,
    )));
    assert_eq!(
        workbench.state_snapshot().hovered_entity_id.as_deref(),
        Some("terrain_chunk_00")
    );

    let menu_bar = menu_root_rect(&mut workbench, "file");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            menu_bar.x + menu_bar.width / 2.0,
            menu_bar.y + menu_bar.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().hovered_entity_id,
        None,
        "打开菜单前后应清空面板悬停状态，避免后续错误穿透"
    );
    assert_eq!(
        workbench.state_snapshot().open_menu.as_deref(),
        Some("file")
    );
}

#[test]
fn editor_workbench_menu_opening_blocks_new_hover_updates_below_menu() {
    let mut workbench = reference_menu_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let hierarchy = workbench
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy panel rect");
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let tree =
        workbench.read_state(|state| EditorWorkbench::hierarchy_tree_for_state(content, state));
    let first = tree
        .row_rect_for_key("terrain_chunk_00")
        .expect("terrain row");
    let second = tree.row_rect_for_key("player").expect("player row");

    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        first.x + first.width * 0.5,
        first.y + first.height * 0.5,
    )));
    assert_eq!(
        workbench.state_snapshot().hovered_entity_id.as_deref(),
        Some("terrain_chunk_00")
    );

    let menu = menu_root_rect(&mut workbench, "file");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            menu.x + menu.width / 2.0,
            menu.y + menu.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().open_menu.as_deref(),
        Some("file")
    );
    assert_eq!(workbench.state_snapshot().hovered_entity_id, None);

    let _ = workbench.handle_event(&UiEvent::pointer_move(Point::new(
        second.x + second.width * 0.5,
        second.y + second.height * 0.5,
    )));
    assert_eq!(
        workbench.state_snapshot().hovered_entity_id,
        None,
        "menu 打开后，下层 hierarchy 区域不应重建 hover"
    );
}

#[test]
fn editor_workbench_menu_opens_and_dispatches_item() {
    let mut workbench = reference_menu_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let file_rect = menu_root_rect(&mut workbench, "file");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            file_rect.x + 12.0,
            file_rect.y + file_rect.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().open_menu.as_deref(),
        Some("file")
    );

    let item_rect = menu_leaf_rect(&mut workbench, "file", "new_project_3d");
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            item_rect.x + 8.0,
            item_rect.y + item_rect.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    let state = workbench.state_snapshot();
    assert_eq!(state.open_menu, None);
    assert!(!workbench.prompt_dialog.is_open());
    assert_eq!(
        state.console.last_command(),
        Some("menu:file/new_project_3d")
    );
    assert_eq!(workbench.take_host_commands()[0].key, "file/new_project_3d");
}
