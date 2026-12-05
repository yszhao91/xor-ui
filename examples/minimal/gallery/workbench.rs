//! 公开工作台的最小宿主：层级、资源、Inspector、Dock共用原运行时。
//! 视口是有意标明的二维示意；不将UI参考图元冒充生产三维渲染。
use super::widgets::label;
use xor_ui::{
    EditorAsset, EditorAssetKind, EditorAssetModel, EditorEntity, EditorSceneModel,
    EditorWorkbench, InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty,
    InspectorValue, LayoutContainer,
};

pub(super) fn build(root: &mut LayoutContainer) {
    root.add_child(Box::new(label(
        "拖动Dock分隔/标签；层级选择联动Inspector。视口为2D示意，宿主命令只记录。",
    )));
    let workbench = EditorWorkbench::new(968.0, 600.0);
    let entities = vec![
        EditorEntity::new("station", "基地 / Station").with_preview_frame((0.16, 0.20, 0.60, 0.50)),
        EditorEntity::new("habitat", "居住舱 / Habitat")
            .with_parent("station")
            .with_preview_frame((0.24, 0.30, 0.22, 0.25)),
        EditorEntity::new("power", "能源站 / Power")
            .with_parent("station")
            .with_preview_frame((0.55, 0.35, 0.16, 0.18)),
    ];
    let documents = entities
        .iter()
        .map(|entity| {
            InspectorDocument::new(
                vec![entity.id.clone()],
                vec![InspectorComponent::new(
                    "placement",
                    "布置 / Placement",
                    vec![
                        InspectorProperty::new(
                            "label",
                            "名称 / Name",
                            InspectorValue::Text(entity.label.clone()),
                            InspectorEditorKind::Text,
                        ),
                        InspectorProperty::new(
                            "enabled",
                            "启用 / Enabled",
                            InspectorValue::Bool(true),
                            InspectorEditorKind::Checkbox,
                        ),
                    ],
                )],
            )
        })
        .collect();
    assert!(
        workbench
            .replace_scene_model(EditorSceneModel::new(entities, documents).selected(["habitat"]))
    );
    assert!(workbench.replace_asset_model(EditorAssetModel::new(
        "assets",
        vec![
            EditorAsset::new(
                "alloy",
                "alloy.xmt",
                EditorAssetKind::Material,
                "assets/materials"
            ),
            EditorAsset::new("base", "base.xs", EditorAssetKind::Scene, "assets/scenes"),
        ]
    )));
    root.add_child(Box::new(workbench));
}
