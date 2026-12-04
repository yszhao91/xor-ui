//! 原像素身份/图集退休与显式CPU成本对照；不以此代替GPU像素或FPS。
use super::*;
use crate::core::icon::{IconData, SemanticIcon};
#[test]
fn immutable_icon_identity_matches_dynamic_registration_and_survives_atlas_reset() {
    let cached = IconData::shared_semantic(SemanticIcon::Scene, 48).unwrap();
    let data = cached.data();
    let id = cached.image_identity().unwrap();
    let mut images = ImageRenderContext::default();
    assert_eq!(
        images.register(&data.pixels, data.width, data.height, true),
        Some(id)
    );
    images.entries.clear();
    assert_eq!(
        images.register_identified(id, &data.pixels, data.width, data.height, true),
        Some(id)
    );
    assert!(images.entries.contains_key(&id));
    assert_ne!(
        Some(id),
        ImageRenderContext::content_identity(&data.pixels, data.width, data.height, false)
    );
    assert_eq!(
        ImageRenderContext::content_identity(&[], u32::MAX, u32::MAX, false),
        None
    );
    assert_eq!(ImageRenderContext::content_identity(&[], 0, 0, false), None);
}

#[test]
#[ignore = "显式比较原缓存副本/逐次像素散列和不可变共享身份，不是帧率"]
fn cached_icon_draw_cpu_comparison() {
    use std::{hint::black_box, time::Instant};
    let icon = SemanticIcon::Scene;
    let mut old = UIRenderContext::new_headless(100, 100, Theme::dark());
    let mut shared = UIRenderContext::new_headless(100, 100, Theme::dark());
    IconData::get_or_create_semantic(icon, 48).unwrap();
    let mut runs = Vec::new();
    for _ in 0..3 {
        let started = Instant::now();
        for _ in 0..4096 {
            let data = IconData::get_or_create_semantic(icon, 48).unwrap();
            old.draw_icon(&data, Point::new(10., 10.), 16., [1.; 4]);
            black_box(&old.image_renderer.data);
            old.clear();
        }
        let owned_ns = started.elapsed().as_nanos();
        let started = Instant::now();
        for _ in 0..4096 {
            assert!(shared.draw_semantic_icon(icon, Point::new(10., 10.), 16., [1.; 4]));
            black_box(&shared.image_renderer.data);
            shared.clear();
        }
        runs.push(serde_json::json!({"owned_clone_pixel_hash_ns":owned_ns,
            "shared_identity_ns":started.elapsed().as_nanos()}));
    }
    eprintln!(
        "{}",
        serde_json::json!({"icon_size":48,"draws":4096,"runs":runs,
        "scope":"same_cpu_icon_path_not_fps"})
    );
}
