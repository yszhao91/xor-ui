//! 真实原Shader回读，仅追加代表风险；不改变原144图入口或其断言。
use super::super::{
    fixture::{bounds_for, root},
    pixels::changed,
};
use super::{cases::cases, fixture::*};
use crate::{UIRenderContext, UiEvent};
use std::{path::PathBuf, sync::Arc};
mod capture;
use capture::Capture;
#[test]
#[ignore = "根独占GPU；三真实容器、代表DPI与原像素人工审阅"]
fn ai_representative_visual_capture() {
    let output =
        PathBuf::from(std::env::var("XOR_AI_REP_CAPTURE_DIR").expect("设置新独占证据目录"));
    std::fs::create_dir(&output).expect("不能覆盖既有证据目录");
    let requested = std::env::var("XOR_AI_REP_BACKEND").unwrap_or_else(|_| "dx12".into());
    let backends = match requested.as_str() {
        "dx12" => wgpu::Backends::DX12,
        "vulkan" => wgpu::Backends::VULKAN,
        other => panic!("未知后端 {other}，不隐式回退"),
    };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut records = Vec::new();
    for case in cases() {
        let (mut runtime, _headless, _theme) = fixture(case);
        let original = identity(&mut runtime);
        let side = side_identity(&mut runtime);
        let mut ctx = UIRenderContext::new_with_scale_factor(
            (WINDOW.0 as f32 * case.scale) as u32,
            (WINDOW.1 as f32 * case.scale) as u32,
            case.scale,
            theme(case),
            device.clone(),
            queue.clone(),
        )
        .unwrap();
        let panel = bounds_for(&mut runtime, KEY);
        let send = super::super::super::super::geometry::send_rect(panel);
        let more = super::super::super::super::geometry::more_rect(panel);
        let mut capture = Capture::new(&output, case.id, &device, &queue);
        runtime.dispatch_event(&UiEvent::pointer_leave());
        let ready = capture.take(&mut runtime, &mut ctx, "ready");
        hover(&mut runtime, send);
        let send_hover = capture.take(&mut runtime, &mut ctx, "send-hover");
        assert!(
            changed(&ready, &send_hover, &ctx, send) > 4,
            "真实Send hover必须反馈"
        );
        hover(&mut runtime, more);
        let more_hover = capture.take(&mut runtime, &mut ctx, "more-tooltip");
        assert!(changed(&ready, &more_hover, &ctx, more) > 4);
        if case.states_anchor {
            root(&mut runtime)
                .with_state(|s| s.chat_editors.get_mut(KEY).unwrap().input.set_value(""));
            runtime.dispatch_event(&UiEvent::pointer_leave());
            let disabled = capture.take(&mut runtime, &mut ctx, "disabled");
            hover(&mut runtime, send);
            let disabled_hover = capture.take(&mut runtime, &mut ctx, "disabled-hover");
            assert_eq!(changed(&disabled, &disabled_hover, &ctx, send), 0);
            assert!(changed(&ready, &disabled, &ctx, send) > 4);
            root(&mut runtime).with_state(|s| {
                let view = s.chat_editors.get_mut(KEY).unwrap();
                view.input.set_value("原草稿🧩");
                view.model.busy = true;
            });
            runtime.dispatch_event(&UiEvent::pointer_leave());
            let stop = capture.take(&mut runtime, &mut ctx, "stop");
            hover(&mut runtime, send);
            let stop_hover = capture.take(&mut runtime, &mut ctx, "stop-hover");
            assert!(changed(&ready, &stop, &ctx, send) > 4);
            assert!(changed(&stop, &stop_hover, &ctx, send) > 4);
        }
        assert_eq!(identity(&mut runtime), original);
        assert_eq!(side_identity(&mut runtime), side);
        assert!(root(&mut runtime).take_host_commands().is_empty());
        records.push(serde_json::json!({"case":case.id,"actual_region":format!("{:?}",root(&mut runtime).view_region(KEY)),
            "target_width":case.width,"actual_panel":[panel.x,panel.y,panel.width,panel.height],"scale":case.scale,
            "dark":case.dark,"source_identity":[original.0.to_string(),original.1.to_string(),original.2.to_string()],
            "states_anchor":case.states_anchor,"frames":capture.records}));
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(output.join("representative.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "schema":"xor-ai-ui-representative/1","requested_backend":requested,"adapter":format!("{:?}",adapter.get_info()),
        "shader":"crates/xor-ui/src/shaders/ui.wgsl","scope":"original UiRuntime and GPU readback; not native physical input or full UI qualification",
        "logical_window":[WINDOW.0,WINDOW.1],"unimplemented_states":["pressed"],"cases":records,
    })).unwrap()).unwrap();
}
