//! 原产品菜单事实和真实工作台文件表面的GPU像素；不代替原生窗口或行业编辑能力。
use super::{UIRenderContext, draw, profile};
use crate::{Component, Point, Rect, SemanticIcon, Transform2D, UiEvent, UiRuntime};
use std::{path::Path, sync::Arc};

#[path = "native_file_controls/fixture.rs"]
mod fixture;
#[path = "native_file_controls/pixels.rs"]
mod pixels;

const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;

#[test]
#[ignore = "Root独占真实GPU：原App导出菜单、原Explorer/Tab、浅深四DPI及16/20px参考"]
fn native_file_icons_original_workbench_visual_capture() {
    let folder = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须指定独占证据目录");
    let output = Path::new(&folder);
    std::fs::create_dir_all(output).unwrap();
    let profile = profile::load(&folder);
    let sources = fixture::verify_sources();
    fixture::verify_menu_factory(profile);
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").expect("显式后端");
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("本节点仅接受DX12/Vulkan"),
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
            crate::set_theme(theme.clone());
            let mut runtime = fixture::workbench(profile);
            let mut ctx = UIRenderContext::new_with_scale_factor(
                WIDTH,
                HEIGHT,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            let case = format!("{name}-{}", (scale * 100.0) as u32);
            pixels::layout(&mut runtime, &mut ctx);
            let geometry = fixture::geometry(&mut runtime);
            let references = pixels::reference_rail(&mut ctx, &geometry);
            pixels::save(
                output,
                &format!("native-files-{case}-normal.png"),
                &mut ctx,
                &device,
                &queue,
            );
            let row = geometry
                .iter()
                .find(|item| item.path == "工程材料.xem")
                .unwrap()
                .tree;
            runtime.dispatch_event(&UiEvent::pointer_move(fixture::center(row)));
            pixels::layout(&mut runtime, &mut ctx);
            pixels::save(
                output,
                &format!("native-files-{case}-tree-hover.png"),
                &mut ctx,
                &device,
                &queue,
            );
            let tab = geometry
                .iter()
                .find(|item| item.path == "时序.xq")
                .unwrap()
                .tab;
            runtime.dispatch_event(&UiEvent::pointer_move(fixture::center(tab)));
            pixels::layout(&mut runtime, &mut ctx);
            pixels::save(
                output,
                &format!("native-files-{case}-tab-hover.png"),
                &mut ctx,
                &device,
                &queue,
            );
            fixture::click_menu(&mut runtime, "file");
            pixels::layout(&mut runtime, &mut ctx);
            for branch in ["file/new", "file/new/native_media"] {
                let rect = fixture::menu_rect(&mut runtime, branch);
                runtime.dispatch_event(&UiEvent::pointer_move(fixture::center(rect)));
                pixels::layout(&mut runtime, &mut ctx);
            }
            let menu_rows = fixture::menu_rows(&mut runtime);
            let hovered = menu_rows[0].1;
            runtime.dispatch_event(&UiEvent::pointer_move(fixture::center(hovered)));
            pixels::layout(&mut runtime, &mut ctx);
            for (key, rect) in &menu_rows {
                pixels::assert_original_icon_quad(&ctx, *rect, key);
            }
            pixels::save(
                output,
                &format!("native-files-{case}-new-menu-hover.png"),
                &mut ctx,
                &device,
                &queue,
            );
            assert!(
                fixture::workbench_root(&mut runtime)
                    .take_host_commands()
                    .iter()
                    .all(|item| item.key != "project/inline_file")
            );
            records.push(serde_json::json!({
                "theme":name,"scale":scale,"file_geometry":geometry,"menu_rows":menu_rows,
                "references":references,"actual_control_logical_icon_px":16,
                "font_paths":ctx.text_renderer.font_system.as_ref().unwrap().font_paths(),
                "actual_control_physical_icon_px":16.0*scale,
                "reference_only_logical_icon_px":[16,20],
                "tooltip":{"supported_by_surfaces":{"explorer":true,"document_tab":false,"new_menu":false},
                    "scope":"捕获即时hover与图标；Explorer提示即时显示且可能遮邻行；本测试不验Tooltip正文或显示资格"}
            }));
        }
    }
    crate::reset_theme();
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(output.join("native-file-controls.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "backend":backend,"adapter":format!("{:?}",adapter.get_info()),"sources":sources,
        "logical_size":[WIDTH,HEIGHT],"cases":records,"png_count":32,
        "scope":"原App导出贡献→原工作台Menu/Explorer/文件Dock→生产UI Shader；非原生窗口/Monaco/文件I/O/物理输入",
        "open_items":["Explorer已有即时路径类型Tooltip；文件Tab和菜单类型Tooltip仍未补；延迟策略未实现，遮挡与设计需看图审查","20逻辑px仅原StyledIcon参考，实际文件表面固定16逻辑px","图标含义仍需人工审阅"]
    })).unwrap()).unwrap();
}
