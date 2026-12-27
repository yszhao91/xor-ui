use super::*;
use image::{DynamicImage, ImageBuffer, Rgba};

#[test]
fn every_semantic_icon_rasterizes_at_editor_sizes_without_fallback() {
    let mut keys = std::collections::HashSet::new();
    for &semantic in SemanticIcon::all_required() {
        assert!(keys.insert(semantic.key()), "图标缓存键重复：{semantic:?}");
        for size in [16, 20, 24, 32, 48] {
            let data = IconData::from_semantic(semantic, size).expect("必需图标必须可栅格化");
            assert!(
                matches!(data.icon_type, IconType::Semantic(actual) if actual == semantic),
                "{semantic:?} 在 {size}px 使用了回退资源"
            );
            assert_eq!(data.pixels.len(), (size * size * 4) as usize);
            assert!(
                data.pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] != 0),
                "{semantic:?} 在 {size}px 完全透明"
            );
        }
    }
    assert!(SemanticIcon::all_required().contains(&SemanticIcon::Paste));
    assert!(SemanticIcon::all_required().contains(&SemanticIcon::Fallback));
}

#[test]
fn existing_semantic_serialization_and_resource_names_remain_stable() {
    // Serde 二进制格式使用枚举顺序，以已发布主线为基准；新语义追加在其 Fallback 之后。
    assert_eq!(SemanticIcon::Frame as usize, 70);
    assert_eq!(SemanticIcon::Fallback as usize, 80);
    assert_eq!(SemanticIcon::StartupScene as usize, 213);
    assert_eq!(SemanticIcon::Fullscreen as usize, 214);
    assert_eq!(SemanticIcon::Fullscreen.file_name(), "fullscreen.svg");
    assert_eq!(SemanticIcon::Move3D as usize, 67);
    assert_eq!(SemanticIcon::Duplicate as usize, 22);
    assert_eq!(
        serde_json::to_string(&SemanticIcon::Move3D).unwrap(),
        "\"Move3D\""
    );
    assert_eq!(SemanticIcon::Move3D.file_name(), "move-3-d.svg");
    assert_eq!(SemanticIcon::Frame.file_name(), "frame.svg");
    assert_ne!(
        SemanticIcon::SelectBox.file_name(),
        SemanticIcon::Frame.file_name()
    );
    assert_ne!(
        SemanticIcon::Stop.file_name(),
        SemanticIcon::Play.file_name()
    );
}

#[test]
fn test_svg_icon() {
    // 使用完整的 SVG 格式
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><circle cx="12" cy="12" r="10" fill="black"/></svg>"#;
    let icon = IconData::from_svg(svg, 24);

    if let Err(e) = &icon {
        eprintln!("SVG parsing error: {}", e);
    }

    assert!(icon.is_ok(), "Failed to parse SVG");
    let icon = icon.unwrap();
    assert_eq!(icon.width, 24);
    assert_eq!(icon.height, 24);
}

#[test]
fn test_unicode_icon() {
    let icon = IconData::from_unicode("🔍", 16.0);
    assert!(icon.is_ok());
}

#[test]
fn test_svg_fragment_icon() {
    let svg = r#"<path d="m9 18 6-6-6-6" />"#;
    let icon = IconData::from_svg(svg, 24).expect("fragment should be wrapped as SVG");

    assert_eq!(icon.width, 24);
    assert_eq!(icon.height, 24);
    assert!(icon.pixels.iter().any(|pixel| *pixel > 0));
}

#[test]
fn required_semantic_icons_exist() {
    let missing = missing_semantic_icons();
    assert!(missing.is_empty(), "missing semantic icons: {:?}", missing);
}

#[test]
fn transparent_png_resize_preserves_aspect_ratio() {
    let mut img = ImageBuffer::from_pixel(16, 8, Rgba([0, 0, 0, 0]));
    for x in 0..16 {
        img.put_pixel(x, 4, Rgba([255, 0, 0, 255]));
    }
    let icon = IconData::from_image_bytes(
        &{
            let mut bytes = std::io::Cursor::new(Vec::new());
            DynamicImage::ImageRgba8(img)
                .write_to(&mut bytes, image::ImageFormat::Png)
                .unwrap();
            bytes.into_inner()
        },
        Some(32),
    )
    .expect("png icon should resize");

    assert_eq!(icon.width, 32);
    assert_eq!(icon.height, 32);
    assert_eq!(icon.pixels[3], 0, "letterbox area should stay transparent");
}
