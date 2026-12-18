use super::*;

#[test]
fn host_asset_model_replaces_reference_catalog_and_selection() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let model = EditorAssetModel::new(
        "project://assets",
        vec![
            EditorAsset::new(
                "asset:mesh",
                "hero.glb",
                EditorAssetKind::Model,
                "assets / characters",
            ),
            EditorAsset::new(
                "asset:script",
                "hero.rs",
                EditorAssetKind::Script,
                "assets / gameplay",
            ),
        ],
    )
    .selected("asset:script");

    assert!(workbench.replace_asset_model(model));
    assert_eq!(
        workbench.selected_asset_id().as_deref(),
        Some("asset:script")
    );
    assert_eq!(workbench.read_state(|state| state.assets.len()), 2);
}

#[test]
fn host_asset_model_accepts_empty_catalog_and_rejects_duplicate_ids() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    assert!(workbench.replace_asset_model(EditorAssetModel::new("project://assets", Vec::new(),)));
    assert_eq!(workbench.selected_asset_id(), None);

    let duplicate = EditorAsset::new(
        "asset:duplicate",
        "duplicate.toml",
        EditorAssetKind::Data,
        "assets / data",
    );
    assert!(!workbench.replace_asset_model(EditorAssetModel::new(
        "project://assets",
        vec![duplicate.clone(), duplicate],
    )));
}

#[test]
fn project_catalog_only_materializes_visible_tiles_and_scrolls_by_row() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let assets = (0..40)
        .map(|index| {
            EditorAsset::new(
                format!("asset:{index}"),
                format!("asset_{index}.rs"),
                EditorAssetKind::Script,
                "project / scripts",
            )
        })
        .collect();
    assert!(workbench.replace_asset_model(EditorAssetModel::new("project", assets)));

    let rect = xor_ui::core::Rect::new(0.0, 0.0, 300.0, 240.0);
    let first_page =
        EditorWorkbench::project_asset_tiles(rect, &workbench.read_state(Clone::clone));
    assert!(first_page.len() < 40);
    assert_eq!(first_page[0].0.id, "asset:0");

    assert!(workbench.handle_project_wheel(xor_ui::core::Point::new(20.0, 120.0), -1.0, rect,));
    let second_page =
        EditorWorkbench::project_asset_tiles(rect, &workbench.read_state(Clone::clone));
    let columns = crate::editor::workbench::layout::project_tile_columns(rect);
    assert_eq!(second_page[0].0.id, format!("asset:{columns}"));
}

#[test]
fn project_search_matches_name_path_detail_and_status() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let assets = vec![
        EditorAsset::new(
            "asset:model",
            "hero.glb",
            EditorAssetKind::Model,
            "characters",
        )
        .with_detail("Playable hero"),
        EditorAsset::new(
            "asset:script",
            "world.rs",
            EditorAssetKind::Script,
            "gameplay",
        )
        .with_workflow("", EditorAssetStatus::Direct, 0, None),
    ];
    assert!(workbench.replace_asset_model(EditorAssetModel::new("project", assets)));
    workbench.with_state(|state| {
        state.project_search.set_value("direct");
        state.refresh_asset_search_query();
    });

    let visible = EditorWorkbench::project_asset_tiles(
        xor_ui::core::Rect::new(0.0, 0.0, 300.0, 240.0),
        &workbench.read_state(Clone::clone),
    );

    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].0.id, "asset:script");
}

#[test]
fn asset_drop_request_serializes_as_stable_application_action() {
    let request = EditorAssetDropRequest {
        asset_id: "asset:42".to_string(),
        name: "hero.glb".to_string(),
        kind: EditorAssetKind::Model,
        source_path: "assets/hero.glb".to_string(),
        scene_position: [0.25, 0.75],
    };

    let action = request.clone().into_application_action().expect("action");
    let decoded: EditorAssetDropRequest =
        serde_json::from_str(action.payload.as_deref().expect("payload")).expect("request");

    assert_eq!(action.name, EDITOR_ASSET_DROP_ACTION);
    assert_eq!(decoded, request);
}

#[test]
fn large_catalog_search_materializes_only_cached_matches_and_visible_tiles() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let assets = (0..10_000)
        .map(|index| {
            EditorAsset::new(
                format!("asset:{index}"),
                format!("resource_{index}.rs"),
                EditorAssetKind::Script,
                "project / scripts",
            )
        })
        .collect();
    assert!(workbench.replace_asset_model(EditorAssetModel::new("project", assets)));
    workbench.with_state(|state| {
        state.project_search.set_value("resource_9876");
        state.refresh_asset_search_query();
        assert_eq!(state.visible_asset_indices.len(), 1);
    });

    let tiles = EditorWorkbench::project_asset_tiles(
        xor_ui::core::Rect::new(0.0, 0.0, 300.0, 240.0),
        &workbench.read_state(Clone::clone),
    );

    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].0.id, "asset:9876");
}

#[test]
fn resource_length_follows_reimport_without_opening_other_tabs() {
    let mut workbench = EditorWorkbench::new(960., 640.);
    workbench.open_resource_document("Assets/model.glb", 52);
    workbench.refresh_resource_lengths([("Assets/model.glb", 178), ("Assets/unrelated.glb", 14)]);
    workbench.read_state(|s| {
        assert_eq!(s.resource_documents.len(), 1);
        assert_eq!(s.resource_documents["Assets/model.glb"], 178);
    });
}
