//! 共享图标与旧复制/散列路径走同一生产Shader，逐字节核对颜色、mask、DPI及图集退休。
use super::{UIRenderContext, draw};
use crate::core::icon::{IconData, SemanticIcon};
use crate::{Point, Rect};
use std::{path::Path, sync::Arc};

fn populate(ctx: &mut UIRenderContext, keys: &[String], shared: bool) {
    ctx.fill_rounded_rect(
        Rect::new(0., 0., 768., 512.),
        768.,
        512.,
        0.,
        ctx.theme.colors.bg_base,
    );
    for (index, key) in keys.iter().enumerate() {
        let position = Point::new(
            (index % 16) as f32 * 48. + 8.,
            (index / 16) as f32 * 32. + 4.,
        );
        let color = ctx.theme.colors.text_primary;
        if shared {
            assert!(ctx.draw_icon_key(key, position, 24., color), "{key}");
        } else {
            let data = if let Some(icon) = SemanticIcon::from_key(key) {
                IconData::get_or_create_semantic(icon, 48).unwrap()
            } else {
                IconData::get_or_create_builtin(key, 48)
                    .unwrap()
                    .data()
                    .clone()
            };
            ctx.draw_icon(
                &data,
                position,
                24.,
                if key.starts_with("material:") {
                    [1.; 4]
                } else {
                    color
                },
            );
        }
    }
}

#[test]
#[ignore = "需要真实DX12 GPU；缓存/旧路径浅深色DPI逐像素与退休重传合同"]
fn shared_icon_pixels_match_owned_path_after_atlas_retirement() {
    let output = std::env::var("XOR_CACHED_ICON_CAPTURE_DIR").expect("请设置本次证据目录");
    std::fs::create_dir_all(&output).unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    std::fs::write(
        Path::new(&output).join("adapter.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info())}),
        )
        .unwrap(),
    )
    .unwrap();
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.),
        ("dark", crate::editor_dark_theme(), 1.),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
        ("light-200", crate::editor_light_theme(), 2.),
    ] {
        let light = name.starts_with("light");
        let mut keys: Vec<String> = SemanticIcon::all_required()
            .iter()
            .map(|icon| icon.key().into())
            .collect();
        keys.extend(
            crate::builtin_icon_names("codicon")
                .into_iter()
                .take(16)
                .map(|key| format!("codicon:{key}")),
        );
        for path in ["main.rs", "README.md", "image.png", "thing.unknown"] {
            keys.push(crate::file_icon_key(path, false, false, light));
        }
        keys.push(crate::file_icon_key("src", true, false, light));
        keys.push(crate::file_icon_key("src", true, true, light));
        let height = ((keys.len().div_ceil(16) * 32).max(32)) as u32;
        let (width_px, height_px) = ((768. * scale) as u32, (height as f32 * scale) as u32);
        let make_context = || {
            UIRenderContext::new_with_scale_factor(
                width_px,
                height_px,
                scale,
                theme.clone(),
                Arc::clone(&device),
                Arc::clone(&queue),
            )
            .unwrap()
        };
        let mut owned = make_context();
        let mut shared = make_context();
        populate(&mut owned, &keys, false);
        populate(&mut shared, &keys, true);
        let reference = draw::capture(&device, &queue, &owned);
        let pixels = draw::capture(&device, &queue, &shared);
        image::save_buffer(
            Path::new(&output).join(format!("owned-{name}.png")),
            &reference,
            width_px,
            height_px,
            image::ColorType::Rgba8,
        )
        .unwrap();
        assert!(
            pixels.as_chunks::<4>().0.iter().any(|p| p[0] != p[1]),
            "必须包含真实彩色文件图标"
        );
        let differences = reference
            .iter()
            .zip(&pixels)
            .filter(|(a, b)| a != b)
            .count();
        image::save_buffer(
            Path::new(&output).join(format!("shared-{name}.png")),
            &pixels,
            width_px,
            height_px,
            image::ColorType::Rgba8,
        )
        .unwrap();
        assert_eq!(differences, 0, "{name}共享路径像素变了");
        shared.clear();
        shared.image_renderer.entries.clear();
        shared.image_renderer.next_x = 0;
        shared.image_renderer.next_y = 0;
        shared.image_renderer.row_height = 0;
        shared
            .register_image(&vec![255; 48 * 48 * 4], 48, 48)
            .unwrap();
        populate(&mut shared, &keys, true);
        let restored = draw::capture(&device, &queue, &shared);
        assert_eq!(
            reference
                .iter()
                .zip(&restored)
                .filter(|(a, b)| a != b)
                .count(),
            0,
            "{name}退休后重传丢图"
        );
    }
    assert!(pollster::block_on(validation.pop()).is_none());
}
