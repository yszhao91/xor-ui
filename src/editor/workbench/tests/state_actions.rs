//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};

#[test]
fn editor_workbench_dispatches_actions_into_shared_state() {
    let workbench = reference_workbench(980.0, 640.0);

    workbench.dispatch_action(EditorAction::RecordConsoleCommand(
        "menu:file/new_scene".to_string(),
    ));
    assert_eq!(
        workbench.state_snapshot().console.last_command(),
        Some("menu:file/new_scene")
    );
    workbench.with_state(|state| state.console_input.set_value("build"));

    workbench.dispatch_actions(vec![
        EditorAction::SetSceneTool(SceneToolMode::Rect),
        EditorAction::TogglePlayMode,
        EditorAction::SelectEntities {
            entity_ids: vec!["directional_light".to_string()],
            primary_id: "directional_light".to_string(),
        },
        EditorAction::SetExpandedEntities(vec!["world_root".to_string()]),
        EditorAction::SetAssetFilter(AssetFilter::Material),
        EditorAction::SelectAsset("weapon_material".to_string()),
        EditorAction::SetOpenMenu(Some("window".to_string())),
        EditorAction::SubmitConsoleInput,
    ]);

    let state = workbench.state_snapshot();
    assert_eq!(state.scene_tool, SceneToolMode::Rect);
    assert!(state.play_mode);
    assert_eq!(state.selected_entity_id, "directional_light");
    assert_eq!(state.expanded_entity_ids, vec!["world_root".to_string()]);
    assert_eq!(state.asset_filter, AssetFilter::Material);
    assert_eq!(state.selected_asset_id.as_deref(), Some("weapon_material"));
    assert_eq!(
        EditorWorkbench::selected_asset(&state)
            .expect("selected asset")
            .kind,
        EditorAssetKind::Material
    );
    assert_eq!(state.open_menu.as_deref(), Some("window"));
    assert!(!state.console_input.focused);
    assert!(state.console_input.value().is_empty());
    assert_eq!(state.console.last_command(), Some("build"));
}

#[test]
fn editor_workbench_applies_runtime_asset_picker_response_to_inspector() {
    let mut workbench = reference_workbench(1200.0, 760.0);
    workbench.dispatch_action(EditorAction::SelectAsset("weapon_material".to_string()));
    let request = xor_ui::AssetPickerRequest {
        scope: Default::default(),
        selected_entity_ids: vec!["player".to_string()],
        component_id: "mesh_renderer".to_string(),
        property_id: "material".to_string(),
        current: xor_ui::AssetReference::new("Material", "player_material", "player.mat"),
        anchor: Rect::new(900.0, 200.0, 240.0, 28.0),
    };

    assert!(workbench.open_asset_picker_request(&request));
    assert!(workbench.asset_picker.is_open());
    assert_eq!(
        workbench.state_snapshot().selected_property("material"),
        Some(&xor_ui::InspectorValue::Asset(request.current.clone()))
    );
    let root = workbench.read_state(|state| state.asset_root_path.clone());
    assert!(workbench.commit_asset_picker_result(
        &request,
        &root,
        xor_ui::AssetPickerResult::Selected("weapon_material".into())
    ));
    assert_eq!(
        workbench.state_snapshot().selected_property("material"),
        Some(&xor_ui::InspectorValue::Asset(xor_ui::AssetReference::new(
            "Material",
            "weapon_material",
            "weapon.mat"
        )))
    );
}

#[test]
fn editor_workbench_project_filter_and_asset_tiles_are_stateful() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let project = workbench
        .dock_layout
        .panel_rect("project")
        .expect("project panel rect");
    let content = EditorWorkbench::dock_content_rect(project);
    let (_, material_chip) = EditorWorkbench::project_filter_rects(content)
        .into_iter()
        .find(|(filter, _)| *filter == AssetFilter::Material)
        .expect("material filter chip");

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            material_chip.x + 8.0,
            material_chip.y + 8.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().asset_filter,
        AssetFilter::Material
    );
    assert_eq!(
        EditorWorkbench::selected_asset(&workbench.state_snapshot())
            .expect("selected asset")
            .kind,
        EditorAssetKind::Material
    );

    let snapshot = workbench.state_snapshot();
    let material_tiles = EditorWorkbench::project_asset_tiles(content, &snapshot);
    let (_, weapon_tile) = material_tiles
        .into_iter()
        .find(|(asset, _)| asset.id == "weapon_material")
        .unwrap_or_else(|| {
            panic!(
                "weapon material tile; content={content:?}, filters={:?}",
                EditorWorkbench::project_filter_rects(content)
            )
        });
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            weapon_tile.x + 8.0,
            weapon_tile.y + 8.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().selected_asset_id.as_deref(),
        Some("weapon_material")
    );
}
