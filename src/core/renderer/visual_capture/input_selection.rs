//! 原 Input 的活动/非活动选区真实 GPU 回读；不包含原生窗口或系统剪贴板。
use super::{UIRenderContext, draw};
use crate::{
    ClipboardCommand, Component, EditCommand, Input, InputConfig, InputType, UiEvent, UiRuntime,
};
use std::{path::Path, sync::Arc};
const TEXT: &str = "原作者中文🧩";

fn input(kind: InputType) -> Input {
    let mut config = InputConfig::new().value(TEXT);
    config.input_type = kind;
    let mut input = Input::new(config).size(520., 96.);
    input.transform_mut().set_position(24., 24.);
    input
}
fn frame(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    ctx.clear();
    runtime.render(ctx);
    draw::capture(device, queue, ctx)
}
fn save(dir: &str, name: &str, ctx: &UIRenderContext, pixels: &[u8]) {
    image::save_buffer(
        Path::new(dir).join(name),
        pixels,
        ctx.width,
        ctx.height,
        image::ColorType::Rgba8,
    )
    .unwrap();
}

#[test]
#[ignore = "需要真实 GPU；显式审查原 Input 活动/非活动选区和 DPI"]
fn input_selection_focus_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须设置独占证据目录");
    std::fs::create_dir_all(&output).unwrap();
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").unwrap_or_else(|_| "dx12".into());
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("未知 GPU 后端"),
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let mut records = Vec::new();
    for (theme_name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.0),
        ("dark", crate::editor_dark_theme(), 1.0),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
    ] {
        crate::set_theme(theme.clone());
        for (kind_name, kind) in [
            ("input", InputType::Text),
            ("textarea", InputType::Textarea),
        ] {
            let mut ctx = UIRenderContext::new_with_scale_factor(
                (600. * scale) as u32,
                (180. * scale) as u32,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            let mut plain = UiRuntime::new(input(kind));
            let unselected = frame(&mut plain, &mut ctx, &device, &queue);
            let value = input(kind);
            let id = value.id();
            let mut runtime = UiRuntime::new(value);
            runtime.synchronize_native_focus(id, true);
            runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
            let active = frame(&mut runtime, &mut ctx, &device, &queue);
            save(
                &output,
                &format!("{kind_name}-{theme_name}-active.png"),
                &ctx,
                &active,
            );
            runtime.dispatch_event(&UiEvent::Window(crate::core::WindowEvent::Unfocused));
            let inactive = frame(&mut runtime, &mut ctx, &device, &queue);
            save(
                &output,
                &format!("{kind_name}-{theme_name}-inactive.png"),
                &ctx,
                &inactive,
            );
            let changed = inactive
                .as_chunks::<4>()
                .0
                .iter()
                .zip(unselected.as_chunks::<4>().0.iter())
                .filter(|(a, b)| a != b)
                .count();
            assert!(changed > 50, "非活动选区应保留可见反馈，不能退化为无选区");
            runtime.synchronize_native_focus(id, true);
            assert_eq!(
                runtime
                    .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
                    .clipboard_commands,
                vec![ClipboardCommand::Write(TEXT.into())]
            );
            let restored = frame(&mut runtime, &mut ctx, &device, &queue);
            save(
                &output,
                &format!("{kind_name}-{theme_name}-restored.png"),
                &ctx,
                &restored,
            );
            records.push(serde_json::json!({"kind":kind_name,"theme":theme_name,"scale":scale,"inactive_selection_pixels":changed}));
        }
    }
    crate::reset_theme();
    std::fs::write(Path::new(&output).join("input-selection.json"),serde_json::to_vec_pretty(&serde_json::json!({
        "adapter":format!("{:?}",adapter.get_info()),"backend":backend,"scope":"原 Input / 生产 UI WGSL 的 GPU 像素与 Runtime 选区；不代表原生窗口/IME/OS 剪贴板", "records":records
    })).unwrap()).unwrap();
}
