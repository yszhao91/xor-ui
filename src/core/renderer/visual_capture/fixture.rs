//! 有代表性的长名称、属性与资源诊断数据；不代表场景 GPU 能力已经完成。
use crate::{
    EditorAsset, EditorAssetKind, EditorAssetModel, EditorAssetStatus, EditorConsoleEntry,
    EditorConsoleLevel, EditorEntity, EditorSceneModel, EditorWorkbench, InspectorComponent,
    InspectorDocument, InspectorEditorKind, InspectorProperty, InspectorValue,
};

pub(super) fn populate(workbench: &EditorWorkbench) {
    let root = EditorEntity::new("studio", "摄影棚 HDR 照明与反射 · 主场景");
    let mut entities = vec![
        root,
        EditorEntity::new("helmet", "DamagedHelmet · 原件15452三角形 · 材质检查")
            .with_parent("studio")
            .with_tag("展示资产"),
        EditorEntity::new("camera", "摄影机 · 透视构图与近远裁剪").with_parent("studio"),
        EditorEntity::new("light", "主光源 · 暖色区域照明").with_parent("studio"),
        EditorEntity::new("props", "道具与装饰 · 长名称裁剪诊断").with_parent("studio"),
        EditorEntity::new("prop", "壁灯_实例03 · 已锁定的隐藏道具").with_parent("props"),
    ];
    entities[4].is_folder = true;
    entities[5].locked = true;
    entities[5].hidden = true;
    let document = InspectorDocument::new(
        vec!["helmet".to_string()],
        vec![
            InspectorComponent::new(
                "transform",
                "Transform",
                vec![
                    InspectorProperty::new(
                        "position",
                        "位置",
                        InspectorValue::Vector(vec![0.0, 1.5, -4.0]),
                        InspectorEditorKind::Vector,
                    ),
                    InspectorProperty::new(
                        "rotation",
                        "旋转",
                        InspectorValue::Vector(vec![0.0, 15.0, 0.0]),
                        InspectorEditorKind::Vector,
                    ),
                ],
            )
            .removable(false),
        ],
    );
    assert!(
        workbench.replace_scene_model(
            EditorSceneModel::new(entities, vec![document]).selected(["helmet"])
        )
    );
    let assets = [
        ("mesh", "DamagedHelmet.mesh", EditorAssetKind::Model),
        ("material", "头盔金属与磨损.mat", EditorAssetKind::Material),
        ("texture", "头盔基础颜色.png", EditorAssetKind::Texture),
        ("prefab", "展示台组合.prefab", EditorAssetKind::Prefab),
        ("audio", "环境音循环.wav", EditorAssetKind::Audio),
        ("script", "交互逻辑.py", EditorAssetKind::Script),
        ("animation", "待机动作.anim", EditorAssetKind::Animation),
        ("scene", "摄影棚场景.xscene", EditorAssetKind::Scene),
        ("data", "展示设置.json", EditorAssetKind::Data),
    ]
    .into_iter()
    .map(|(id, name, kind)| {
        EditorAsset::new(id, name, kind, "assets").with_workflow(
            format!("assets/{name}"),
            EditorAssetStatus::Ready,
            0,
            None,
        )
    })
    .collect();
    assert!(workbench.replace_asset_model(EditorAssetModel::new("assets", assets)));
    workbench.push_console_entry(EditorConsoleEntry::new(
        "视觉诊断",
        "此处只验证真实 UI 组件；场景渲染由外部视口提供。",
        EditorConsoleLevel::Info,
    ));
    workbench.push_console_entry(EditorConsoleEntry::new("名称裁剪与布局检查", "包含中文、英文和长路径的记录不会覆盖旁边的按钮或面板：assets/studio/characters/DamagedHelmet/materials/helmet_surface.mat", EditorConsoleLevel::Warning));
}
