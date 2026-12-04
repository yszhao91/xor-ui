//! 原App菜单事实→原Menu/ContextMenu→真实SVG与生产GPU；不替代领域动作验收。
use super::{UIRenderContext, draw, profile};
use crate::{
    Component, ContextMenu, ContextMenuConfig, ContextMenuItem, Menu, Point, Rect, SemanticIcon,
    Transform2D, UiEvent, UiRuntime,
};
use std::{path::Path, sync::Arc};

mod fixture;
use fixture::{capture_target, center, click, layout};

const WIDTH: u32 = 1120;
const HEIGHT: u32 = 640;

fn menu(runtime: &mut UiRuntime) -> &mut Menu {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn popup(runtime: &mut UiRuntime) -> &mut ContextMenu {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
#[ignore = "真实GPU：先导出原App笔刷/重命名贡献，浅深1x2x与原SVG逐像素对照"]
fn terrain_brush_and_rename_original_menu_icons_visual_capture() {
    let folder = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("独占导出/捕获目录");
    let output = Path::new(&folder);
    let exported: serde_json::Value = serde_json::from_slice(
        &std::fs::read(output.join("product-profile.json")).expect("先运行原App导出桥"),
    )
    .unwrap();
    assert_eq!(
        exported["brush_icon_observation"]["schema"],
        "xor.terrain-brush.icon-profile/v1"
    );
    let profile = profile::load(&folder);
    let menu_items = (profile.menu_factory.unwrap())();
    let scene = menu_items.iter().find(|item| item.key == "scene").unwrap();
    let brush = scene
        .children
        .iter()
        .find(|item| item.key == "terrain_brush")
        .unwrap();
    assert_eq!(brush.icon, Some(SemanticIcon::Brush));
    assert!(!brush.disabled);
    let context: Vec<ContextMenuItem> =
        serde_json::from_value(exported["brush_icon_context"].clone()).unwrap();
    let rename = context
        .iter()
        .find(|item| item.key == "edit/rename")
        .unwrap();
    assert_eq!(rename.command.as_deref(), Some("edit/rename"));
    assert_eq!(rename.icon, Some(SemanticIcon::Edit));
    assert!(!rename.disabled);
    let brush_svg = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/icons/svg/brush.svg"));
    // Edit实际先取Codicons edit，不把Lucide pencil文件名误当最终消费资源。
    let codicons: std::collections::BTreeMap<String, String> = serde_json::from_str(include_str!(
        concat!(env!("CARGO_MANIFEST_DIR"), "/icons/vendor/codicons.json")
    ))
    .unwrap();
    assert!(!codicons.contains_key("brush"));
    let edit_svg = &codicons["edit"];
    for (icon, svg) in [
        (SemanticIcon::Brush, brush_svg),
        (SemanticIcon::Edit, edit_svg.as_str()),
    ] {
        let actual = crate::core::icon::IconData::from_semantic(icon, 48).unwrap();
        assert!(
            matches!(actual.icon_type, crate::core::icon::IconType::Semantic(value) if value == icon)
        );
        assert_eq!(
            actual.pixels,
            crate::core::icon::IconData::from_svg(svg, 48)
                .unwrap()
                .pixels
        );
    }
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("只接受本节点两真实后端"),
        },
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
        for scale in [1.0, 2.0] {
            crate::set_theme(theme.clone());
            let mut ctx = UIRenderContext::new_with_scale_factor(
                WIDTH,
                HEIGHT,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            let name = format!("{theme_name}-{}", (scale * 100.0) as u32);
            let mut original = Menu::horizontal(menu_items.clone())
                .position(24.0, 24.0)
                .size(WIDTH as f32 - 48.0, 28.0);
            original.update_transform(&Transform2D::identity());
            let mut runtime = UiRuntime::new(original);
            layout(&mut runtime, &mut ctx);
            let top = menu(&mut runtime).command_rect("scene").unwrap();
            click(&mut runtime, top);
            layout(&mut runtime, &mut ctx);
            assert_eq!(menu(&mut runtime).current_open_key(), Some("scene"));
            let row = menu(&mut runtime)
                .command_rect("scene/terrain_brush")
                .unwrap();
            runtime.dispatch_event(&UiEvent::pointer_move(center(row)));
            let mut brush_record = capture_target(
                &mut runtime,
                &mut ctx,
                (device.as_ref(), queue.as_ref()),
                row,
                brush_svg,
                "scene/terrain_brush",
                &output.join(format!("brush-menu-{name}-hover.png")),
            );
            assert!(menu(&mut runtime).take_clicked_key().is_none());
            click(&mut runtime, row);
            assert_eq!(
                menu(&mut runtime).take_clicked_key().as_deref(),
                Some("scene/terrain_brush")
            );
            assert!(menu(&mut runtime).current_open_key().is_none());
            brush_record["selected_original_command"] = serde_json::json!("scene/terrain_brush");
            let mut original = ContextMenu::with_config(
                context.clone(),
                ContextMenuConfig {
                    menu_width: 280.0,
                    submenu_width: 264.0,
                    trigger_on_right_click: false,
                    ..Default::default()
                },
            )
            .size(WIDTH as f32, HEIGHT as f32);
            original.update_transform(&Transform2D::identity());
            original.open_at(Point::new(24.0, 76.0));
            let mut runtime = UiRuntime::new(original);
            layout(&mut runtime, &mut ctx);
            let row = popup(&mut runtime).command_rect("edit/rename").unwrap();
            runtime.dispatch_event(&UiEvent::pointer_move(center(row)));
            assert_eq!(popup(&mut runtime).hovered_key(), Some("edit/rename"));
            let mut rename_record = capture_target(
                &mut runtime,
                &mut ctx,
                (device.as_ref(), queue.as_ref()),
                row,
                edit_svg,
                "edit/rename",
                &output.join(format!("rename-context-{name}-hover.png")),
            );
            assert!(popup(&mut runtime).take_clicked_key().is_none());
            click(&mut runtime, row);
            assert_eq!(
                popup(&mut runtime).take_clicked_key().as_deref(),
                Some("edit/rename")
            );
            assert!(!popup(&mut runtime).is_open());
            rename_record["selected_original_command"] = serde_json::json!("edit/rename");
            records.push(serde_json::json!({"theme":theme_name,"scale":scale,"brush":brush_record,"rename":rename_record}));
        }
    }
    crate::reset_theme();
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(output.join("terrain-brush-gpu.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "backend":backend,"adapter":format!("{:?}",adapter.get_info()),"logical_size":[WIDTH,HEIGHT],
        "scope":"原App贡献→原Menu/ContextMenu→生产Shader与原SVG；非领域执行/物理输入/性能",
        "references":{"brush":"icons/svg/brush.svg (Lucide ISC)","edit":"icons/vendor/codicons.json::edit (CC BY 4.0)"},
        "cases":records,"png_count":8
    })).unwrap()).unwrap();
}
