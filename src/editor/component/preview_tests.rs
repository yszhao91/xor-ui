//! 真实引用预览随原文档重建保留；更换像素不污染作者状态或撤销。
use super::*;
use std::{collections::HashMap, sync::Arc};

#[test]
fn inspector_resource_preview_survives_author_edits_undo_and_catalog_removal() {
    let reference = AssetReference::new("Texture", "texture", "albedo.png");
    let document = InspectorDocument::new(
        vec!["entity".into()],
        vec![InspectorComponent::new(
            "material",
            "材质",
            vec![
                super::super::InspectorProperty::new(
                    "albedo",
                    "基础颜色纹理",
                    PropertyGridValue::Asset(reference.clone()),
                    super::super::InspectorEditorKind::Asset,
                ),
                super::super::InspectorProperty::new(
                    "roughness",
                    "粗糙度",
                    PropertyGridValue::Number(0.2),
                    super::super::InspectorEditorKind::Number,
                ),
            ],
        )],
    );
    let mut inspector = EditorInspector::new(InspectorSession::new(document.clone()));
    let preview = crate::AssetPreview::new(vec![17, 34, 51, 128].into(), 1, 1).unwrap();
    inspector.set_asset_previews(Arc::new(HashMap::from([(
        "texture".into(),
        preview.clone(),
    )])));
    assert_eq!(
        inspector.property_grid().asset_preview(&reference),
        Some(&preview)
    );
    assert_eq!(inspector.session().document(), &document);
    assert!(!inspector.session().can_undo());
    assert!(inspector.assign_value("material", "roughness", PropertyGridValue::Number(0.7)));
    assert_eq!(
        inspector.property_grid().asset_preview(&reference),
        Some(&preview)
    );
    assert!(inspector.undo());
    assert_eq!(inspector.session().document(), &document);
    assert_eq!(
        inspector.property_grid().asset_preview(&reference),
        Some(&preview)
    );
    inspector.set_asset_previews(Arc::new(HashMap::new()));
    assert!(
        inspector
            .property_grid()
            .asset_preview(&reference)
            .is_none()
    );
    assert_eq!(inspector.session().document(), &document);
    assert!(inspector.redo());
}
