//! 原响应式fixture仅有一个中性实体/零资产；通过宿主交换API补真实目录。
use super::*;
use crate::editor::workbench::{EditorAsset, EditorEntity, EditorSceneModel};
use crate::{EditorAssetKind, InspectorDocument};

pub(super) struct Sources {
    pub entity_a: String,
    pub entity_b: String,
    pub assets: Vec<EditorAsset>,
    pub root_path: String,
}

pub(super) fn install(runtime: &mut UiRuntime) -> Sources {
    let entity_a = "context-entity-a".to_owned();
    let entity_b = "context-entity-b".to_owned();
    let entities = vec![
        EditorEntity::new(&entity_a, CONTEXT_NAME),
        EditorEntity::new(&entity_b, CONTEXT_NAME),
    ];
    let documents = [&entity_a, &entity_b]
        .into_iter()
        .map(|id| InspectorDocument::new(vec![id.clone()], Vec::new()))
        .collect();
    assert!(root(runtime).replace_scene_model(
        EditorSceneModel::new(entities, documents).selected([entity_a.clone()])
    ));
    assert_eq!(root(runtime).selected_entity_id(), entity_a);
    assert!(root(runtime).read_state(|state| {
        state.entities.len() == 2
            && state.entity_inspectors.contains_key(&entity_a)
            && state.entity_inspectors.contains_key(&entity_b)
    }));
    let assets = vec![
        EditorAsset::new(
            "context-asset-a",
            CONTEXT_NAME,
            EditorAssetKind::Model,
            "models/a.glb",
        ),
        EditorAsset::new(
            "context-asset-b",
            CONTEXT_NAME,
            EditorAssetKind::Model,
            "models/b.glb",
        ),
    ];
    // 此字符串仅为原资源目录的fixture范围，不作为项目Session来源。
    let root_path = "context-fixture-assets".to_owned();
    assert!(root(runtime).replace_asset_model(
        EditorAssetModel::new(&root_path, assets.clone()).selected("context-asset-a")
    ));
    assert_eq!(
        root(runtime).selected_asset_id().as_deref(),
        Some("context-asset-a")
    );
    Sources {
        entity_a,
        entity_b,
        assets,
        root_path,
    }
}
