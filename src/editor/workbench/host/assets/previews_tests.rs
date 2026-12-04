//! 宿主图片发布和逐出不重置浏览位置，不留下隐藏表单的旧图片所有权或作者历史。
use super::*;
#[test]
fn preview_publication_and_eviction_keep_author_and_browser_state() {
    let w = EditorWorkbench::new(1200.0, 760.0);
    w.replace_asset_model(
        EditorAssetModel::new(
            "project",
            vec![
                EditorAsset::new("model", "hero.glb", EditorAssetKind::Model, "Assets")
                    .with_workflow("", EditorAssetStatus::Ready, 0, None),
            ],
        )
        .selected("model"),
    );
    let before = w.read_state(|state| state.selected_inspector().session().document().clone());
    w.with_state(|state| state.asset_scroll_row = 7);
    let preview = AssetPreview::new(vec![12, 34, 56, 255].into(), 1, 1).unwrap();
    assert!(w.publish_asset_previews([("model".into(), Some(preview.clone()))]));
    assert_eq!(
        w.read_state(|state| state.assets[0].thumbnail.clone()),
        Some(preview)
    );
    assert_eq!(w.read_state(|state| state.asset_scroll_row), 7);
    assert!(!w.publish_asset_previews([("missing".into(), None)]));
    assert!(w.publish_asset_previews([("model".into(), None)]));
    assert!(w.read_state(|state| state.assets[0].thumbnail.is_none()));
    assert_eq!(
        w.read_state(|state| state.selected_inspector().session().document().clone()),
        before
    );
    assert!(!w.read_state(|state| state.selected_inspector().session().can_undo()));
    assert_eq!(w.selected_asset_id().as_deref(), Some("model"));
}
