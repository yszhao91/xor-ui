//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::core::{PointerButton, PointerModifiers, PointerPhase};

#[test]
fn editor_workbench_hierarchy_tree_toggle_persists_expanded_state() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let hierarchy = workbench
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy panel rect");
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let tree_rect = EditorWorkbench::hierarchy_tree_rect(content);
    let world_root_switcher = Point::new(tree_rect.x + 12.0, tree_rect.y + 13.0);

    assert!(
        workbench
            .state_snapshot()
            .expanded_entity_ids
            .iter()
            .any(|key| key == "world_root")
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(world_root_switcher)),
        EventPropagation::Stop
    );
    assert!(
        !workbench
            .state_snapshot()
            .expanded_entity_ids
            .iter()
            .any(|key| key == "world_root")
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(world_root_switcher)),
        EventPropagation::Stop
    );
    assert!(
        workbench
            .state_snapshot()
            .expanded_entity_ids
            .iter()
            .any(|key| key == "world_root")
    );
}

#[test]
fn editor_workbench_clicking_hierarchy_updates_selection_state() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let hierarchy = workbench
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy panel rect");
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let entities = workbench.state_snapshot().entities;
    let (_, row) = EditorWorkbench::hierarchy_entity_rows(content, &entities)
        .into_iter()
        .find(|(entity, _)| entity.id == "terrain_chunk_00")
        .expect("terrain entity row");

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            row.x + 12.0,
            row.y + row.height / 2.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().selected_entity_id,
        "terrain_chunk_00"
    );
}

#[test]
fn editor_workbench_hierarchy_supports_ctrl_multi_selection() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let hierarchy = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let entities = workbench.state_snapshot().entities;
    let rows = EditorWorkbench::hierarchy_entity_rows(content, &entities);
    let terrain = rows
        .iter()
        .find(|(entity, _)| entity.id == "terrain_chunk_00")
        .unwrap()
        .1;
    let light = rows
        .iter()
        .find(|(entity, _)| entity.id == "directional_light")
        .unwrap()
        .1;

    workbench.handle_event(&UiEvent::pointer_click(Point::new(
        terrain.x + 80.0,
        terrain.y + terrain.height / 2.0,
    )));
    let ctrl_event = UiEvent::pointer_with_modifiers(
        Point::new(light.x + 80.0, light.y + light.height / 2.0),
        PointerButton::Left,
        PointerPhase::Click,
        PointerModifiers {
            ctrl: true,
            ..Default::default()
        },
    );
    let ctrl_result = workbench.handle_event(&ctrl_event);
    assert_eq!(ctrl_result, EventPropagation::Stop);

    let state = workbench.state_snapshot();
    assert_eq!(
        state.selected_entity_ids,
        vec![
            "terrain_chunk_00".to_string(),
            "directional_light".to_string()
        ]
    );
    assert_eq!(state.selected_entity_id, "directional_light");
    assert_eq!(
        state
            .selected_inspector()
            .session()
            .document()
            .selected_entity_ids,
        vec!["terrain_chunk_00", "directional_light"]
    );
}

#[test]
fn editor_workbench_hierarchy_drag_queues_reparent_with_preview_state() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let hierarchy = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let entities = workbench.state_snapshot().entities;
    let rows = EditorWorkbench::hierarchy_entity_rows(content, &entities);
    let source = rows
        .iter()
        .find(|(entity, _)| entity.id == "weapon_socket")
        .unwrap()
        .1;
    let target = rows
        .iter()
        .find(|(entity, _)| entity.id == "directional_light")
        .unwrap()
        .1;
    let source_point = Point::new(source.x + 90.0, source.y + source.height / 2.0);
    let target_point = Point::new(target.x + 90.0, target.y + target.height / 2.0);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(source_point)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(target_point)),
        EventPropagation::Stop
    );
    let drag = workbench
        .state_snapshot()
        .hierarchy_drag
        .expect("active drag");
    assert!(drag.active);
    assert!(drag.allowed);
    assert_eq!(drag.target_parent_id.as_deref(), Some("directional_light"));
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(target_point)),
        EventPropagation::Stop
    );

    let command = workbench
        .take_host_commands()
        .into_iter()
        .find(|command| command.key == "edit/reparent")
        .expect("reparent command");
    let payload: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["entity_ids"], serde_json::json!(["weapon_socket"]));
    assert_eq!(payload["parent_id"], "directional_light");
}

#[test]
fn editor_workbench_hierarchy_drag_rejects_descendant_cycle() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let hierarchy = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let content = EditorWorkbench::dock_content_rect(hierarchy);
    let entities = workbench.state_snapshot().entities;
    let rows = EditorWorkbench::hierarchy_entity_rows(content, &entities);
    let player = rows
        .iter()
        .find(|(entity, _)| entity.id == "player")
        .unwrap()
        .1;
    let weapon = rows
        .iter()
        .find(|(entity, _)| entity.id == "weapon_socket")
        .unwrap()
        .1;
    let player_point = Point::new(player.x + 90.0, player.y + player.height / 2.0);
    let weapon_point = Point::new(weapon.x + 90.0, weapon.y + weapon.height / 2.0);

    workbench.handle_event(&UiEvent::pointer_down(player_point));
    workbench.handle_event(&UiEvent::pointer_move(weapon_point));
    let drag = workbench
        .state_snapshot()
        .hierarchy_drag
        .expect("active drag");
    assert!(drag.active);
    assert!(!drag.allowed);
    workbench.handle_event(&UiEvent::pointer_click(weapon_point));
    assert!(
        workbench
            .take_host_commands()
            .iter()
            .all(|command| command.key != "edit/reparent")
    );
}

#[test]
fn hierarchy_builds_ten_thousand_entities_in_linear_time_budget() {
    let mut entities = Vec::with_capacity(10_000);
    entities.push(EditorEntity::new("root", "Root"));
    entities.extend((1..10_000).map(|index| {
        EditorEntity::new(format!("entity_{index}"), format!("Entity {index}")).with_parent("root")
    }));

    let started = std::time::Instant::now();
    let nodes = panels::hierarchy_tree_nodes(&entities);
    let elapsed = started.elapsed();
    let node_count = nodes
        .iter()
        .map(|root| 1 + root.children.len())
        .sum::<usize>();

    assert_eq!(node_count, 10_000);
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "10k hierarchy build exceeded budget: {elapsed:?}"
    );
}
