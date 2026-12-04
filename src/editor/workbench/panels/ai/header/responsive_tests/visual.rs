//! 原Runtime+生产UI Shader的显式GPU证据；不证明原生输入或模型执行。
use super::*;
use fixture::*;
use pixels::{changed, frame, save};
use std::{path::PathBuf, sync::Arc};
#[test]
#[ignore = "需要真实GPU；导出AI窄栏/矮Panel、明暗主题和四种DPI"]
fn ai_controls_v2_visual_capture() {
    let output =
        PathBuf::from(std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("设置独占证据目录"));
    std::fs::create_dir_all(&output).unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut records = Vec::new();
    for (theme_name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        crate::set_theme(theme.clone());
        for scale in [1., 1.25, 1.5, 2.] {
            for (width, height) in [(140., 600.), (140., 250.), (320., 600.)] {
                let name = format!("chat-v2-{theme_name}-{scale}-{width}x{height}");
                let (mut runtime, _) = fixture(width, height);
                let mut ctx = UIRenderContext::new_with_scale_factor(
                    (1200. * scale) as u32,
                    (900. * scale) as u32,
                    scale,
                    theme.clone(),
                    device.clone(),
                    queue.clone(),
                )
                .unwrap();
                let panel = bounds_for(&mut runtime, "ai_assistant");
                let send = super::super::super::geometry::send_rect(panel);
                root(&mut runtime).with_state(|state| state.ai_input.set_value(""));
                let disabled = frame(&mut runtime, &mut ctx, &device, &queue);
                hover(&mut runtime, "ai_assistant");
                let disabled_hover = frame(&mut runtime, &mut ctx, &device, &queue);
                assert_eq!(
                    changed(&disabled, &disabled_hover, &ctx, send),
                    0,
                    "disabled图标不能冒出启用hover背景"
                );
                root(&mut runtime).with_state(|state| state.ai_input.set_value("原草稿🧩"));
                runtime.dispatch_event(&crate::UiEvent::pointer_leave());
                let ready = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(changed(&disabled, &ready, &ctx, send) > 4);
                hover(&mut runtime, "ai_assistant");
                let ready_hover = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(
                    changed(&ready, &ready_hover, &ctx, send) > 4,
                    "enabled Send必须有真实GPU hover反馈"
                );
                root(&mut runtime).with_state(|state| state.ai_model.busy = true);
                let stop = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(changed(&ready, &stop, &ctx, send) > 4);
                hover(&mut runtime, "ai_assistant");
                let stop_hover = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(changed(&stop, &stop_hover, &ctx, send) > 4);
                for (suffix, pixels) in [
                    ("disabled", &disabled),
                    ("ready", &ready),
                    ("send-hover", &ready_hover),
                    ("stop", &stop),
                    ("stop-hover", &stop_hover),
                ] {
                    save(&output, &format!("{name}-{suffix}.png"), &ctx, pixels);
                }
                let more = super::super::super::geometry::more_rect(panel);
                runtime.dispatch_event(&crate::UiEvent::pointer_move(crate::Point::new(
                    more.x + more.width / 2.,
                    more.y + more.height / 2.,
                )));
                let more_hover = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(changed(&stop, &more_hover, &ctx, more) > 4);
                save(
                    &output,
                    &format!("{name}-more-hover.png"),
                    &ctx,
                    &more_hover,
                );
                assert!(root(&mut runtime).take_host_commands().is_empty());
                records.push(serde_json::json!({"name":name,"panel":[panel.x,panel.y,panel.width,panel.height],
                    "send":[send.x,send.y,send.width,send.height],"scale":scale}));
            }
        }
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    crate::reset_theme();
    std::fs::write(output.join("ai-chat-controls-v2.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "adapter":format!("{:?}",adapter.get_info()),"shader":"crates/xor-ui/src/shaders/ui.wgsl",
        "scope":"original Runtime/Chat UI only; no native physical input/model execution/cross-message selection acceptance",
        "cases":records})).unwrap()).unwrap();
}
