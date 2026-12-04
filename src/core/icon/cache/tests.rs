//! 原缓存唯一所有权与外部可变副本不能污染共享像素。
use super::*;
fn data(value: u8) -> IconData {
    IconData {
        icon_type: IconType::Image(String::new()),
        width: 1,
        height: 1,
        pixels: vec![value, 20, 30, 255],
    }
}
#[test]
fn shared_hit_and_owned_mutation_preserve_the_original_pixels() {
    let key = "test:immutable-icon-shared";
    let first = get_or_create(key, || Ok(data(10))).unwrap();
    let again = get_or_create(key, || panic!("命中不能重新造图")).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    let mut owned = IconData::get_or_create(key, || panic!("同一原目录")).unwrap();
    owned.pixels[0] = 99;
    assert_eq!(first.data.pixels[0], 10);
    assert_eq!(
        first.image_identity,
        ImageRenderContext::content_identity(&first.data.pixels, 1, 1, false)
    );
}
#[test]
fn replacement_has_content_identity_and_keeps_an_existing_borrow_alive() {
    let key = "test:immutable-icon-replacement";
    let old = get_or_create(key, || Ok(data(10))).unwrap();
    // 只移除本测试键，避免清全局缓存扰动其它并行SVG用例。
    ICON_CACHE.lock().unwrap().remove(key);
    let new = get_or_create(key, || Ok(data(11))).unwrap();
    assert_ne!(old.image_identity, new.image_identity);
    assert_eq!(old.data.pixels[0], 10);
    assert_eq!(new.data.pixels[0], 11);
}
