//! 工作台行为与布局回归测试。

use super::*;

mod profiles;
pub(super) use profiles::reference_toolbar_workbench;
pub(in crate::editor::workbench) use profiles::{
    menu_leaf_rect, menu_root_rect, reference_menu_workbench, reference_runtime_profile,
};

/// 工作台交互测试显式安装自己的数据，禁止依赖生产态 bootstrap 样例。
pub(super) fn reference_workbench(width: f32, height: f32) -> EditorWorkbench {
    reference_workbench_with_profile(width, height, EditorWorkbenchProfile::default())
}

fn reference_workbench_with_profile(
    width: f32,
    height: f32,
    profile: EditorWorkbenchProfile,
) -> EditorWorkbench {
    let workbench = EditorWorkbench::new_with_profile(width, height, profile);
    let entities = vec![
        reference_entity("world_root", "WorldRoot", None, (0.16, 0.18, 0.62, 0.48)),
        reference_entity(
            "main_camera",
            "MainCamera",
            Some("world_root"),
            (0.12, 0.16, 0.16, 0.24),
        ),
        reference_entity(
            "directional_light",
            "DirectionalLight",
            Some("world_root"),
            (0.66, 0.10, 0.14, 0.18),
        ),
        reference_entity(
            "player",
            "Player",
            Some("world_root"),
            (0.36, 0.32, 0.24, 0.20),
        ),
        reference_entity(
            "character_body",
            "CharacterBody",
            Some("player"),
            (0.40, 0.40, 0.18, 0.24),
        ),
        reference_entity(
            "weapon_socket",
            "WeaponSocket",
            Some("player"),
            (0.54, 0.38, 0.10, 0.12),
        ),
        reference_entity(
            "terrain_chunk_00",
            "TerrainChunk_00",
            Some("world_root"),
            (0.18, 0.52, 0.54, 0.18),
        ),
        reference_entity(
            "vfx_ambient_dust",
            "VFX_AmbientDust",
            Some("world_root"),
            (0.60, 0.24, 0.20, 0.16),
        ),
    ];
    let documents = entities
        .iter()
        .map(|entity| reference_inspector(&entity.id))
        .collect::<Vec<_>>();
    assert!(
        workbench
            .replace_scene_model(EditorSceneModel::new(entities, documents).selected(["player"]),)
    );
    assert!(workbench.replace_asset_model(EditorAssetModel::new(
        "assets",
        vec![
            EditorAsset::new(
                "player_mesh",
                "player.mesh",
                EditorAssetKind::Model,
                "assets/characters/player"
            ),
            EditorAsset::new(
                "player_material",
                "player.mat",
                EditorAssetKind::Material,
                "assets/characters/player"
            ),
            EditorAsset::new(
                "player_controller",
                "controller.rs",
                EditorAssetKind::Script,
                "assets/gameplay/player"
            ),
            EditorAsset::new(
                "idle_animation",
                "anim_idle.anim",
                EditorAssetKind::Animation,
                "assets/animation/player"
            ),
            EditorAsset::new(
                "weapon_material",
                "weapon.mat",
                EditorAssetKind::Material,
                "assets/props/weapon"
            ),
        ],
    )));
    workbench
}

pub(super) fn reference_entity(
    id: &str,
    label: &str,
    parent_id: Option<&str>,
    preview_frame: (f32, f32, f32, f32),
) -> EditorEntity {
    let mut entity = EditorEntity::new(id, label)
        .with_tag("TestEntity")
        .with_scene_note(label)
        .with_preview_frame(preview_frame);
    entity.parent_id = parent_id.map(str::to_string);
    entity
}

pub(super) fn reference_inspector(entity_id: &str) -> xor_ui::InspectorDocument {
    let position = if entity_id == "player" {
        vec![12.0, 1.5, -4.0]
    } else {
        vec![0.0, 0.0, 0.0]
    };
    xor_ui::InspectorDocument::new(
        vec![entity_id.to_string()],
        vec![
            xor_ui::InspectorComponent::new(
                "transform",
                "Transform",
                vec![xor_ui::InspectorProperty::new(
                    "position",
                    "Position",
                    xor_ui::InspectorValue::Vector(position),
                    xor_ui::InspectorEditorKind::Vector,
                )],
            )
            .removable(false),
            xor_ui::InspectorComponent::new(
                "mesh_renderer",
                "Mesh Renderer",
                vec![
                    xor_ui::InspectorProperty::new(
                        "material",
                        "Material",
                        xor_ui::InspectorValue::Asset(xor_ui::AssetReference::new(
                            "Material",
                            "player_material",
                            "player.mat",
                        )),
                        xor_ui::InspectorEditorKind::Asset,
                    ),
                    xor_ui::InspectorProperty::new(
                        "mesh_visible",
                        "Visible",
                        xor_ui::InspectorValue::Bool(true),
                        xor_ui::InspectorEditorKind::Checkbox,
                    ),
                ],
            ),
        ],
    )
}

pub(super) fn assert_close(label: &str, actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 0.01,
        "{}: expected {}, got {}",
        label,
        expected,
        actual
    );
}

pub(super) fn assert_rect_within(label: &str, outer: Rect, inner: Rect) {
    assert!(
        inner.x >= outer.x - 0.01,
        "{} x starts outside outer rect: outer={:?}, inner={:?}",
        label,
        outer,
        inner
    );
    assert!(
        inner.y >= outer.y - 0.01,
        "{} y starts outside outer rect: outer={:?}, inner={:?}",
        label,
        outer,
        inner
    );
    assert!(
        inner.x + inner.width <= outer.x + outer.width + 0.01,
        "{} exceeds outer width: outer={:?}, inner={:?}",
        label,
        outer,
        inner
    );
    assert!(
        inner.y + inner.height <= outer.y + outer.height + 0.01,
        "{} exceeds outer height: outer={:?}, inner={:?}",
        label,
        outer,
        inner
    );
}
