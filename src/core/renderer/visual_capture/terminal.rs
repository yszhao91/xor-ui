//! 原工作台终端菜单的真实 GPU 回读；夹具输出不冒充 PTY 或原生窗口验收。
use super::{UIRenderContext, draw, profile};
use crate::{Component, DockLayout, EditorWorkbench, Point, Rect, UiEvent, UiRuntime};
use std::{path::Path, sync::Arc};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
#[ignore = "需要真实 GPU；显式审查终端菜单浅深色、DPI 和禁用/选区状态"]
fn terminal_text_menu_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("请设置证据目录");
    let profile = profile::load(&output);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.0),
        ("dark", crate::editor_dark_theme(), 1.0),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
    ] {
        crate::set_theme(theme.clone());
        let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440., 900., profile));
        let toggle = EditorWorkbench::workspace_shortcut_event("terminal/toggle").unwrap();
        runtime.dispatch_event(&toggle);
        root(&mut runtime).set_host_managed_context_menu(true);
        let handle = root(&mut runtime).terminal_handle();
        handle.set_status(true, "PowerShell · UI capture fixture");
        handle.push_output(
            "PS D:\\Projects\\Xor> xor --help\r\nXor · 中文输出 · terminal menu\r\n".as_bytes(),
        );
        root(&mut runtime).layout();
        let mut dock = DockLayout::new(Rect::new(48., 35., 1392., 843.));
        dock.root = root(&mut runtime).dock_layout_snapshot();
        dock.layout();
        let panel = dock.panel_for_tab("terminal").unwrap();
        let rect = dock.panel_rect(&panel).unwrap();
        let point = Point::new(rect.x + 180., rect.y + rect.height * 0.5);
        for selected in [false, true] {
            for phase in [crate::PointerPhase::Down, crate::PointerPhase::Up] {
                runtime.dispatch_event(&UiEvent::pointer(
                    point,
                    crate::PointerButton::Right,
                    phase,
                ));
            }
            assert!(root(&mut runtime).take_context_menu_request().is_none());
            let mut ctx = UIRenderContext::new_with_scale_factor(
                (1440. * scale) as u32,
                (900. * scale) as u32,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            runtime.render(&mut ctx);
            image::save_buffer(
                Path::new(&output).join(format!("terminal-menu-{name}-{selected}.png")),
                &draw::capture(&device, &queue, &ctx),
                ctx.width,
                ctx.height,
                image::ColorType::Rgba8,
            )
            .unwrap();
            if !selected {
                for key in [crate::KeyCode::End, crate::KeyCode::Enter] {
                    runtime.dispatch_event(&UiEvent::Keyboard(crate::KeyboardEvent::new(
                        key,
                        crate::KeyboardEventType::Down,
                    )));
                }
            }
        }
        // 同一产品菜单在原生文档焦点下显示完整文字动作与真实可用性。
        runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
        root(&mut runtime).open_text_document("edit-menu.md", "# 可复制的文档".into());
        let mut ctx = UIRenderContext::new_with_scale_factor(
            (1440. * scale) as u32,
            (900. * scale) as u32,
            scale,
            theme.clone(),
            device.clone(),
            queue.clone(),
        )
        .unwrap();
        runtime.render(&mut ctx);
        let bounds = root(&mut runtime).text_document_surfaces()[0].bounds;
        let text = Point::new(bounds.x + 30., bounds.y + 20.);
        for event in [
            UiEvent::pointer_down(text),
            UiEvent::pointer_up(text),
            UiEvent::pointer_click(text),
            UiEvent::Text(crate::TextEvent::new("修改")),
        ] {
            runtime.dispatch_event(&event);
        }
        let mut select =
            crate::KeyboardEvent::new(crate::KeyCode::A, crate::KeyboardEventType::Down);
        assert_eq!(
            runtime.focused(),
            root(&mut runtime).text_document_surface_identity("edit-menu.md")
        );
        assert!(
            root(&mut runtime)
                .text_document_snapshot("edit-menu.md")
                .unwrap()
                .0
                .contains("修改")
        );
        select.ctrl = true;
        runtime.dispatch_event(&UiEvent::Keyboard(select));
        let copied = runtime.dispatch_event(&UiEvent::Edit(crate::core::EditCommand::Copy));
        assert!(
            matches!(copied.clipboard_commands.as_slice(), [crate::ClipboardCommand::Write(text)] if text.contains("修改"))
        );
        let edit = root(&mut runtime).menu_command_rect("edit").unwrap();
        let point = Point::new(edit.x + 15., edit.y + edit.height * 0.5);
        for event in [
            UiEvent::pointer_down(point),
            UiEvent::pointer_up(point),
            UiEvent::pointer_click(point),
        ] {
            runtime.dispatch_event(&event);
        }
        assert!(root(&mut runtime).menu_command_rect("edit/copy").is_some());
        ctx.clear();
        runtime.render(&mut ctx);
        image::save_buffer(
            Path::new(&output).join(format!("focused-edit-menu-{name}.png")),
            &draw::capture(&device, &queue, &ctx),
            ctx.width,
            ctx.height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
    std::fs::write(Path::new(&output).join("terminal-menu-gpu.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "adapter":format!("{:?}", adapter.get_info()), "scope":"真实 xor-ui / 生产 UI shader；无物理输入或真实 PTY", "terminal_cases":8,"focused_edit_cases":4
    })).unwrap()).unwrap();
    crate::reset_theme();
}
