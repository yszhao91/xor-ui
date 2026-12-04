//! 资源预览与原选择/筛选/滚动合同，防止只改变绘制而导致后排资源不可访问。
use super::*;
use crate::editor::workbench::layout as workbench_layout;
use crate::editor::workbench::model::AssetFilter;

#[test]
fn resource_readability_keeps_last_row_selectable_and_filter_resets_scroll() {
    let mut workbench = EditorWorkbench::new(1280.0, 800.0);
    let assets = (0..23)
        .map(|index| {
            EditorAsset::new(
                index.to_string(),
                format!("资源{index}"),
                if index == 22 {
                    EditorAssetKind::Texture
                } else {
                    EditorAssetKind::Model
                },
                "Assets/Resources",
            )
        })
        .collect();
    workbench.replace_asset_model(EditorAssetModel::new("project", assets));
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let panel = workbench.project_content_rect().unwrap();
    let area = workbench_layout::project_assets_rect(panel);
    let point = Point::new(area.x + 10.0, area.y + 10.0);
    for _ in 0..23 {
        workbench.handle_project_wheel(point, -120.0, panel);
    }
    let tiles = panels::project_asset_tiles(panel, &workbench.state_snapshot());
    let (_, tile) = tiles
        .iter()
        .find(|(asset, _)| asset.id == "22")
        .expect("最后一项仍可访问");
    let click = Point::new(tile.x + tile.width / 2.0, tile.y + tile.height / 2.0);
    workbench.handle_event(&UiEvent::pointer_click(click));
    assert_eq!(workbench.selected_asset_source_path(), Some(String::new()));
    assert_eq!(
        workbench.state_snapshot().selected_asset_id.as_deref(),
        Some("22")
    );
    workbench.dispatch_action(EditorAction::SetAssetFilter(AssetFilter::Texture));
    let state = workbench.state_snapshot();
    assert_eq!(state.asset_scroll_row, 0);
    assert_eq!(state.visible_asset_indices.len(), 1);
    let tiles = panels::project_asset_tiles(panel, &state);
    assert_eq!(tiles[0].0.id, "22");
}

#[test]
fn resource_readability_uses_previews_and_falls_back_in_short_panels() {
    use std::sync::Arc;
    let preview = crate::AssetPreview::new(Arc::from([128_u8; 16]), 2, 2).unwrap();
    let asset = EditorAsset::new(
        "texture",
        "地表.png",
        EditorAssetKind::Texture,
        "Assets/Textures",
    )
    .with_workflow(
        "source.png",
        EditorAssetStatus::Ready,
        2,
        Some(preview.clone()),
    );
    for (height, compact) in [(260.0, false), (112.0, true)] {
        let panel = Rect::new(20.0, 30.0, 800.0, height);
        let tile = workbench_layout::project_asset_tile_rects(panel)[0];
        let view = panels::asset_item_view_for_tile(asset.clone(), tile, false);
        assert_eq!(view.config.compact, compact);
        assert_eq!(view.config.item.preview, Some(preview.clone()));
        assert_eq!(
            view.config.item.metadata.get("status").map(String::as_str),
            Some("就绪")
        );
        assert!(tile.bottom() < workbench_layout::project_footer_rect(panel).y);
    }
}
