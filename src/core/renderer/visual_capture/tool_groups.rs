//! 生产Toolbar/Shelf的混合工具组GPU回读；不替代App原生鼠标/领域场景验收。
use super::{UIRenderContext, draw};
use crate::{
    CommandPaletteItem, CommandShelf, Component, Point, Rect, SemanticIcon as I, Toolbar,
    ToolbarAppearance, ToolbarConfig, ToolbarGroupStyle as S, ToolbarItem, Transform2D, UiEvent,
    UiRuntime,
};
use std::{path::Path, sync::Arc};
mod edges;
mod fixture;
mod header_capture;
use fixture::{frame, save, toolbar, tools};
#[test]
#[ignore = "需要真实GPU；原Toolbar三组混合与真实Sidebar工具组件的浅深色/四种DPI像素"]
fn toolbar_and_sidebar_group_styles_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须设置独占证据目录");
    std::fs::create_dir_all(&output).unwrap();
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
    for (theme_name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for width in [320.0, 100.0] {
                // 原 Input 构造读取全局主题；必须与本次实际渲染主题一致。
                crate::set_theme(theme.clone());
                let name = format!("{theme_name}-{}-{}", (scale * 100.0) as u32, width as u32);
                let value = toolbar(width);
                let rect = value.item_rect("move").unwrap();
                assert_eq!([rect.width, rect.height], [28.0, 28.0]);
                let geometry=value.layout_items().into_iter().map(|(index,rect)|serde_json::json!({"index":index,"key":value.items[index].key,"rect":[rect.x,rect.y,rect.width,rect.height]})).collect::<Vec<_>>();
                let point = Point::new(
                    24.0 + rect.x + rect.width * 0.5,
                    24.0 + rect.y + rect.height * 0.5,
                );
                let mut runtime = UiRuntime::new(value);
                let mut ctx = UIRenderContext::new_with_scale_factor(
                    600,
                    560,
                    scale,
                    theme.clone(),
                    device.clone(),
                    queue.clone(),
                )
                .unwrap();
                let normal = frame(&mut runtime, &mut ctx, &device, &queue);
                save(
                    &output,
                    &format!("tool-groups-{name}-normal.png"),
                    &ctx,
                    &normal,
                );
                runtime.dispatch_event(&UiEvent::pointer_move(point));
                let hover = frame(&mut runtime, &mut ctx, &device, &queue);
                save(
                    &output,
                    &format!("tool-groups-{name}-hover.png"),
                    &ctx,
                    &hover,
                );
                assert_ne!(normal, hover, "hover必须真实可见");
                // 同一悬停位置开关提示，隔离提示本身的像素变化。
                mounted_toolbar(&mut runtime).config.show_tooltips = true;
                runtime.dispatch_event(&UiEvent::pointer_move(point));
                assert_eq!(mounted_toolbar(&mut runtime).tooltip_key(), Some("move"));
                let tooltip = frame(&mut runtime, &mut ctx, &device, &queue);
                save(
                    &output,
                    &format!("tool-groups-{name}-tooltip.png"),
                    &ctx,
                    &tooltip,
                );
                assert!(hover != tooltip, "悬停必须实际显示名称和快捷键");
                runtime.dispatch_event(&UiEvent::pointer_down(point));
                let pressed = frame(&mut runtime, &mut ctx, &device, &queue);
                save(
                    &output,
                    &format!("tool-groups-{name}-pressed.png"),
                    &ctx,
                    &pressed,
                );
                assert_ne!(hover, pressed, "按下必须真实可见");
                // 按住期间提示被抑制。关掉配置再回读，按压反馈应完全相同。
                assert_eq!(mounted_toolbar(&mut runtime).tooltip_key(), None);
                mounted_toolbar(&mut runtime).config.show_tooltips = false;
                let without_hint = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(pressed == without_hint, "按下时提示不得遮挡操作");
                mounted_toolbar(&mut runtime).config.show_tooltips = true;
                runtime.dispatch_event(&UiEvent::pointer_up(point));
                let first = mounted_toolbar(&mut runtime).take_clicked_key();
                runtime.dispatch_event(&UiEvent::pointer_click(point));
                let second = mounted_toolbar(&mut runtime).take_clicked_key();
                assert_eq!(first.as_deref(), Some("move"));
                assert!(second.is_none());
                let mut shelf = CommandShelf::default();
                shelf.set_items(tools());
                shelf.set_context("Sidebar · 同一个原Toolbar正文");
                shelf.set_bounds(Rect::new(24.0, 24.0, width.max(200.0), 520.0));
                shelf.update_transform(&Transform2D::identity());
                let mut runtime = UiRuntime::new(shelf);
                let pixels = frame(&mut runtime, &mut ctx, &device, &queue);
                save(&output, &format!("tool-shelf-{name}.png"), &ctx, &pixels);
                header_capture::capture(&output, &name, width, &mut ctx, &device, &queue);
                if width == 100.0 {
                    edges::capture(&output, &name, scale, theme.clone(), &device, &queue);
                }
                records.push(serde_json::json!({"case":name,"scale":scale,"width":width,"geometry":geometry,"groups":["icons-only","icon-and-text","icons-only"]}));
            }
        }
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(Path::new(&output).join("tool-groups.json"),serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"backend":backend,"scope":"真实原Toolbar/Shelf离屏UI；不含原生输入/全部工作台/领域性能","cases":records})).unwrap()).unwrap();
}

fn mounted_toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Toolbar>()
        .unwrap()
}
