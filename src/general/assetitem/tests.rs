//! 资源卡片事件、真实预览与类型回归。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use std::sync::Arc;

#[test]
fn production_asset_types_keep_distinct_names_and_icons() {
    assert_ne!(AssetType::Material.icon(), AssetType::Image.icon());
    assert_ne!(AssetType::Prefab.icon(), AssetType::Model.icon());
    assert_ne!(AssetType::Animation.icon(), AssetType::Video.icon());
    for kind in [
        AssetType::Material,
        AssetType::Prefab,
        AssetType::Animation,
        AssetType::Scene,
        AssetType::Data,
    ] {
        assert_ne!(kind.icon(), crate::SemanticIcon::Fallback);
        assert!(!kind.display_name().starts_with("asset.kind."));
        assert!(crate::IconData::get_or_create_semantic(kind.icon(), 48).is_ok());
    }
}

#[test]
fn asset_item_view_clicks_from_world_coordinates() {
    let item = AssetItem::new("hero", "hero.png", "assets/hero.png", AssetType::Image);
    let mut tile = AssetItemView::new(item).position(20.0, 30.0);
    tile.update_transform(&Transform2D::translate(100.0, 200.0));

    let outside = Component::handle_event(
        &mut tile,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(90.0, 210.0)),
    );
    assert_eq!(outside, EventPropagation::Continue);
    assert!(!tile.was_clicked());

    let inside = Component::handle_event(
        &mut tile,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(140.0, 250.0)),
    );
    assert_eq!(inside, EventPropagation::Stop);
    assert!(tile.take_clicked());
    assert!(!tile.was_clicked());
}

#[test]
fn asset_item_view_renders_debug_rects() {
    let item = AssetItem::new(
        "scene",
        "forest_scene.glb",
        "assets/forest_scene.glb",
        AssetType::Model,
    );
    let mut tile = AssetItemView::new(item).selected(true);
    let mut ctx = UIRenderContext::new_headless(240, 180, Theme::light());

    Component::render(&mut tile, &mut ctx);

    let rects = ctx.shape_renderer.debug_fill_rects();
    assert!(rects.len() >= 2);
    assert!(rects.iter().all(|entry| {
        entry.rect.x.is_finite()
            && entry.rect.y.is_finite()
            && entry.rect.width.is_finite()
            && entry.rect.height.is_finite()
    }));
}

#[test]
fn asset_preview_rejects_invalid_rgba_layout() {
    assert!(AssetPreview::new(Arc::from([0_u8; 16]), 2, 2).is_some());
    assert!(AssetPreview::new(Arc::from([0_u8; 15]), 2, 2).is_none());
    assert!(AssetPreview::new(Arc::from([]), 0, 0).is_none());
}
