//! 资源选择写入原作者历史；类型、目录和对象过期均不能误写其他字段。
use super::{fixture::*, *};
use xor_ui::{AssetPickerRequest, AssetPickerResult, AssetReference, InspectorValue};
fn request() -> AssetPickerRequest {
    AssetPickerRequest {
        scope: Default::default(),
        selected_entity_ids: vec!["player".into()],
        component_id: "mesh_renderer".into(),
        property_id: "material".into(),
        current: AssetReference::new("Material", "player_material", "player.mat"),
        anchor: Rect::new(900.0, 200.0, 240.0, 28.0),
    }
}
#[test]
fn resource_confirm_is_one_author_undo_and_rejects_wrong_type_failed_and_stale_requests() {
    let mut w = reference_workbench(1200.0, 760.0);
    let request = request();
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    let root = w.read_state(|s| s.asset_root_path.clone());
    assert!(w.open_asset_picker_request(&request));
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
    w.with_state(|s| {
        s.assets.push(EditorAsset::new(
            "texture",
            "image.png",
            EditorAssetKind::Texture,
            "Assets",
        ));
        let mut failed =
            EditorAsset::new("failed", "failed.mat", EditorAssetKind::Material, "Assets");
        failed.status = EditorAssetStatus::Failed("bad import".into());
        s.assets.push(failed);
    });
    for (id, root) in [
        ("texture", root.as_str()),
        ("failed", root.as_str()),
        ("weapon_material", "another project"),
    ] {
        assert!(!w.commit_asset_picker_result(
            &request,
            root,
            AssetPickerResult::Selected(id.into())
        ));
        assert_eq!(
            w.read_state(|s| s.selected_inspector().session().document().clone()),
            before
        );
    }
    assert!(w.commit_asset_picker_result(
        &request,
        &root,
        AssetPickerResult::Selected("weapon_material".into())
    ));
    assert!(!w.commit_asset_picker_result(&request, &root, AssetPickerResult::Cleared));
    let mut history = w.read_state(|s| s.selected_inspector().session().clone());
    assert!(history.undo());
    assert_eq!(history.document(), &before);
    assert!(!history.undo());
    assert!(history.redo());
}
#[test]
fn resource_clear_and_locate_use_separate_author_and_browser_state() {
    let mut w = reference_workbench(1200.0, 760.0);
    let request = request();
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    w.dispatch_action(EditorAction::SetAssetFilter(AssetFilter::Texture));
    assert!(w.locate_asset_reference(&request.current));
    assert_eq!(w.selected_asset_id().as_deref(), Some("player_material"));
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
    let root = w.read_state(|s| s.asset_root_path.clone());
    assert!(w.commit_asset_picker_result(&request, &root, AssetPickerResult::Cleared));
    assert_eq!(
        w.state_snapshot().selected_property("material"),
        Some(&InspectorValue::Asset(AssetReference::empty("Material")))
    );
    let mut history = w.read_state(|s| s.selected_inspector().session().clone());
    assert!(history.undo());
    assert_eq!(history.document(), &before);
}

#[test]
fn project_directory_composes_with_type_and_search_and_catalog_refresh() {
    let w = reference_workbench(1200.0, 760.0);
    w.replace_asset_model(EditorAssetModel::new(
        "assets",
        vec![
            EditorAsset::new("a", "rock.png", EditorAssetKind::Texture, "Assets/Rocks"),
            EditorAsset::new("b", "leaf.png", EditorAssetKind::Texture, "Assets/Plants"),
            EditorAsset::new("c", "rock.glb", EditorAssetKind::Model, "Assets/Rocks"),
        ],
    ));
    w.with_state(|s| {
        s.project_directory.set_value("Assets/Rocks");
        assert!(s.refresh_asset_directory());
        assert_eq!(s.visible_asset_indices.len(), 2);
        s.apply_asset_filter(AssetFilter::Texture);
        assert_eq!(s.visible_asset_indices.len(), 1);
        s.project_search.set_value("leaf");
        s.refresh_asset_search_query();
        assert!(s.visible_asset_indices.is_empty());
        s.project_search.set_value("rock");
        s.refresh_asset_search_query();
        assert_eq!(s.visible_asset_indices.len(), 1);
    });
    w.replace_asset_model(EditorAssetModel::new(
        "assets",
        vec![EditorAsset::new(
            "b",
            "leaf.png",
            EditorAssetKind::Texture,
            "Assets/Plants",
        )],
    ));
    assert!(w.read_state(|s| s.asset_directory.is_empty()));
}

#[test]
fn background_asset_preview_updates_open_picker_and_inspector_without_author_changes() {
    let mut w = reference_workbench(1200.0, 760.0);
    let request = request();
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    assert!(w.open_asset_picker_request(&request));
    let preview = crate::AssetPreview::new(vec![12, 34, 56, 255].into(), 1, 1).unwrap();
    let root = w.read_state(|s| s.asset_root_path.clone());
    w.replace_asset_model(EditorAssetModel::new(
        root,
        vec![
            EditorAsset::new(
                "player_material",
                "player.mat",
                EditorAssetKind::Material,
                "Assets",
            )
            .with_workflow("", EditorAssetStatus::Ready, 0, Some(preview.clone())),
        ],
    ));
    assert_eq!(
        w.read_state(|s| s
            .selected_inspector()
            .property_grid()
            .asset_preview(&request.current)
            .cloned()),
        Some(preview)
    );
    w.refresh_asset_picker_catalog();
    let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    Component::render(&mut w.asset_picker, &mut ctx);
    assert!(
        ctx.image_renderer
            .data
            .vertices
            .as_chunks::<4>()
            .0
            .iter()
            .any(|quad| {
                (quad[1].position[0] - quad[0].position[0] - 184.0).abs() < 0.01
                    && (quad[2].position[1] - quad[0].position[1] - 184.0).abs() < 0.01
            }),
        "已打开的弹窗必须实际绘制后台新到达的详情图像"
    );
    assert!(w.asset_picker.take_result().is_none());
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
    assert!(!w.read_state(|s| s.selected_inspector().session().can_undo()));
}
