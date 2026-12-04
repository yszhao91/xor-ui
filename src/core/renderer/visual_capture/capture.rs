//! 显式运行的编辑器视觉证据：使用实际组件和生产 WGSL，不替代原生场景验收。
use super::UIRenderContext;
use crate::core::component::Component;
use std::sync::Arc;

use super::{assets, draw, fixture, profile};

#[test]
#[ignore = "需要真实 GPU；显式导出编辑器浅/深色与 DPI 视觉证据"]
fn editor_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("请设置证据输出目录");
    std::fs::create_dir_all(&output).unwrap();
    let profile = profile::load(&output);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    std::fs::write(std::path::Path::new(&output).join("gpu-adapter.json"),
        serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"shader":"crates/xor-ui/src/shaders/ui.wgsl","scene_rendering":"UI_ONLY_NO_EXTERNAL_SCENE_PASS"})).unwrap()).unwrap();
    super::snapping::capture(&output, profile, &device, &queue);
    super::vscode::capture(&output, profile, &device, &queue);
    super::native_icons::capture(&output, &device, &queue);
    super::file_tabs::capture(&output, profile, &device, &queue);
    for (name, theme, scale, width, height) in [
        ("light", crate::editor_light_theme(), 1.0, 1280, 800),
        ("dark", crate::editor_dark_theme(), 1.0, 1280, 800),
        ("light-125", crate::editor_light_theme(), 1.25, 1280, 800),
        ("dark-150", crate::editor_dark_theme(), 1.5, 1280, 800),
        ("light-200", crate::editor_light_theme(), 2.0, 1280, 800),
        ("narrow", crate::editor_dark_theme(), 1.0, 640, 800),
        ("compact-light", crate::editor_light_theme(), 1.0, 800, 600),
        ("compact-dark", crate::editor_dark_theme(), 1.0, 800, 600),
    ] {
        crate::set_theme(theme.clone());
        let mut workbench =
            crate::EditorWorkbench::new_with_profile(width as f32, height as f32, profile);
        fixture::populate(&workbench);
        let physical_width = (width as f32 * scale) as u32;
        let physical_height = (height as f32 * scale) as u32;
        let mut ctx = UIRenderContext::new_with_scale_factor(
            physical_width,
            physical_height,
            scale,
            theme.clone(),
            Arc::clone(&device),
            Arc::clone(&queue),
        )
        .unwrap();
        Component::render(&mut workbench, &mut ctx);
        let pixels = draw::capture(&device, &queue, &ctx);
        let file = std::path::Path::new(&output).join(format!("editor-{name}.png"));
        image::save_buffer(
            file,
            &pixels,
            physical_width,
            physical_height,
            image::ColorType::Rgba8,
        )
        .unwrap();
        if name == "light" || name == "dark" {
            let mut gallery = UIRenderContext::new_with_scale_factor(
                960,
                240,
                1.0,
                theme,
                Arc::clone(&device),
                Arc::clone(&queue),
            )
            .unwrap();
            assets::render(&mut gallery);
            image::save_buffer(
                std::path::Path::new(&output).join(format!("assets-{name}.png")),
                &draw::capture(&device, &queue, &gallery),
                960,
                240,
                image::ColorType::Rgba8,
            )
            .unwrap();
            Component::handle_event(
                &mut workbench,
                &mut crate::EventCtx::default(),
                &crate::UiEvent::pointer_click(crate::Point::new(176.0, 15.0)),
            );
            ctx.clear();
            Component::render(&mut workbench, &mut ctx);
            let pixels = draw::capture(&device, &queue, &ctx);
            image::save_buffer(
                std::path::Path::new(&output).join(format!("editor-{name}-menu.png")),
                &pixels,
                physical_width,
                physical_height,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    crate::reset_theme();
}
