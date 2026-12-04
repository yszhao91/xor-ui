//! 原分类真实GPU像素；Runtime注入不替代物理键盘/IME窗口验收。
use super::*;
use crate::{
    ImeEvent, KeyCode, KeyboardEvent, KeyboardEventType, TextEvent, UiRuntime, WindowEvent,
};
use std::{path::Path, sync::Arc};
#[path = "category_gpu_tests/fixture.rs"]
mod fixture;
use fixture::*;

fn capture_case(
    output: &str,
    name: &str,
    width: f32,
    ctx: &mut UIRenderContext,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) -> serde_json::Value {
    let mut runtime = fixture::runtime(width);
    let search = search_point(&mut runtime);
    click(&mut runtime, search);
    dispatch(&mut runtime, UiEvent::Text(TextEvent::new("工具")));
    dispatch(&mut runtime, UiEvent::key_down(KeyCode::Tab));
    let original = observe(&mut runtime);
    assert_eq!(
        runtime.focused(),
        Some(original.toolbar),
        "必须通过实际Tab取得原Toolbar焦点"
    );
    assert_eq!(original.draft, "工具");
    let catalog = root(&mut runtime).items().to_vec();
    let (category, bounds) = category_target(&mut runtime);
    let target = center(bounds);
    let mut images = Vec::new();
    let mut capture = |runtime: &mut UiRuntime, state: &str| {
        let pixels = frame(runtime, ctx, device, queue);
        let file = format!("shelf-category-{name}-{state}.png");
        save(output, &file, ctx, &pixels);
        images.push(file);
        background_patch(ctx, &pixels, bounds)
    };
    let normal = capture(&mut runtime, "normal");
    assert_original(&mut runtime, &original, None);
    dispatch(&mut runtime, UiEvent::pointer_move(target));
    let hover = capture(&mut runtime, "hover");
    assert_ne!(normal, hover, "原分类背景必须存在真实GPU hover差异");
    assert_original(&mut runtime, &original, None);
    dispatch(&mut runtime, UiEvent::pointer_down(target));
    let pressed = capture(&mut runtime, "pressed");
    assert_ne!(hover, pressed, "原分类按压必须可见");
    assert_eq!(runtime.focused(), Some(original.toolbar));
    assert_original(&mut runtime, &original, None);
    dispatch(&mut runtime, UiEvent::Window(WindowEvent::Unfocused));
    let cancelled = capture(&mut runtime, "cancelled");
    assert_ne!(pressed, cancelled);
    assert_eq!(
        cancelled, normal,
        "取消必须撤销同一实际区域的hover和pressed"
    );
    assert_original(&mut runtime, &original, None);
    for event in [UiEvent::pointer_up(target), UiEvent::pointer_click(target)] {
        dispatch(&mut runtime, event);
        assert_original(&mut runtime, &original, None);
    }
    let tail = capture(&mut runtime, "cancelled-tail");
    assert_original(&mut runtime, &original, None);
    assert_eq!(cancelled, tail);
    click(&mut runtime, target);
    assert_original(&mut runtime, &original, category.as_deref());
    let selected = capture(&mut runtime, "selected");
    assert_original(&mut runtime, &original, category.as_deref());
    assert_ne!(tail, selected, "freshDown仍须沿原owner选中分类");
    click(&mut runtime, search);
    dispatch(&mut runtime, UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(original.toolbar));
    let mut key = KeyboardEvent::new(KeyCode::PageDown, KeyboardEventType::Down);
    key.ctrl = true;
    dispatch(&mut runtime, UiEvent::Keyboard(key.clone()));
    let second = root(&mut runtime).categories()[1].clone();
    assert_original(&mut runtime, &original, Some(&second));
    let keyboard = capture(&mut runtime, "keyboard");
    assert_original(&mut runtime, &original, Some(&second));
    assert_ne!(selected, keyboard);
    assert_eq!(normal, keyboard, "切到后一分类须撤销前一分类的原背景选中态");
    key.repeat = true;
    dispatch(&mut runtime, UiEvent::Keyboard(key));
    assert_original(&mut runtime, &original, Some(&second));
    click(&mut runtime, search);
    dispatch(&mut runtime, UiEvent::Ime(ImeEvent::Enabled));
    dispatch(
        &mut runtime,
        UiEvent::Ime(ImeEvent::Preedit("pin".into(), Some(3))),
    );
    let composing = observe(&mut runtime);
    assert_eq!(composing.preedit.as_deref(), Some("pin"));
    assert_eq!(composing.draft, original.draft);
    assert_eq!(composing.history, original.history);
    assert_eq!(composing.search, original.search);
    assert_eq!(composing.toolbar, original.toolbar);
    let mut key = KeyboardEvent::new(KeyCode::PageDown, KeyboardEventType::Down);
    key.ctrl = true;
    dispatch(&mut runtime, UiEvent::Keyboard(key));
    assert_original(&mut runtime, &composing, Some(&second));
    let ime = capture(&mut runtime, "ime-negative");
    assert_original(&mut runtime, &composing, Some(&second));
    assert_eq!(keyboard, ime, "IME期间不得改分类背景");
    dispatch(&mut runtime, UiEvent::Ime(ImeEvent::Disabled));
    for (code, expected) in [(KeyCode::Z, ""), (KeyCode::Y, "工具")] {
        let mut key = KeyboardEvent::new(code, KeyboardEventType::Down);
        key.ctrl = true;
        dispatch(&mut runtime, UiEvent::Keyboard(key));
        let current = observe(&mut runtime);
        assert_eq!(
            current.draft, expected,
            "原Input历史必须仍能实际撤销/重做原草稿"
        );
        assert_eq!(current.search, original.search);
        assert_eq!(current.toolbar, original.toolbar);
        assert!(current.preedit.is_none());
        assert_eq!(
            root(&mut runtime).selected_category(),
            Some(second.as_str())
        );
    }
    assert_eq!(root(&mut runtime).items(), catalog.as_slice());
    assert_eq!(images.len(), 8);
    serde_json::json!({"case":name,"actual_shelf_logical_width":width,"scale":ctx.scale_factor,
        "logical_window":[ctx.width,ctx.height],"physical_capture":[(ctx.width as f32*ctx.scale_factor) as u32,(ctx.height as f32*ctx.scale_factor) as u32],
        "category":category,"category_world_rect":[bounds.x,bounds.y,bounds.width,bounds.height],
        "background_sample_world_rect":[bounds.x+4.0,bounds.y+6.0,2.0,bounds.height-12.0],
        "search_id":original.search.to_string(),"toolbar_id":original.toolbar.to_string(),"draft":original.draft,
        "history":original.history,"ime_preedit":composing.preedit,"ime_cursor":composing.ime_cursor,"images":images,
        "normal_hover_differ":normal!=hover,"hover_pressed_differ":hover!=pressed,"normal_cancel_equal":normal==cancelled,
        "cancel_tail_equal":cancelled==tail,"fresh_selected_differ":tail!=selected,"keyboard_restores_first_background":normal==keyboard,
        "ime_does_not_change_category_background":keyboard==ime,"original_input_selection_caret_generation_history_preserved":true,
        "no_tool_domain_or_clipboard_action":true,"catalog_unchanged":true,"original_history_roundtrip":true})
}

#[test]
#[ignore = "需要真实GPU：原分类16case八状态/原焦点与IME负向像素"]
fn shelf_category_controls_gpu_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须提供独占证据目录");
    std::fs::create_dir_all(&output).unwrap();
    let manifest = Path::new(&output).join("shelf-category.json");
    assert!(!manifest.exists(), "不得覆盖旧证据");
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").unwrap_or_else(|_| "dx12".into());
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("未知GPU后端"),
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut records = Vec::new();
    for (name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for width in [260.0, 96.0] {
                crate::set_theme(theme.clone());
                let name = format!("{name}-{}-{}", (scale * 100.0) as u32, width as u32);
                let mut ctx = UIRenderContext::new_with_scale_factor(
                    400,
                    720,
                    scale,
                    theme.clone(),
                    device.clone(),
                    queue.clone(),
                )
                .unwrap();
                records.push(capture_case(
                    &output, &name, width, &mut ctx, &device, &queue,
                ));
            }
        }
    }
    assert_eq!(records.len(), 16);
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(manifest,serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"requested_backend":backend,
        "cases":records,"scope":"原Shelf/原Toolbar与Input、生产UI GPU/字体；不替代物理输入/原生IME弹窗/全部工作台验收"})).unwrap()).unwrap();
}
