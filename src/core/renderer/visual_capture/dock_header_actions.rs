//! 原 Dock 标题按钮的正常/hover/按下/取消真实 GPU 图；不含原生指针或 PTY。
use super::{UIRenderContext, draw};
use crate::{
    Component, DockHeaderAction, DockLayout, DockNode, DockTabPresentation, Point, Rect, UiEvent,
    UiRuntime,
};
use std::{path::Path, sync::Arc};

fn frame(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    ctx.clear();
    runtime.render(ctx);
    // 与原Ribbon夹具相同：布局始终看逻辑尺寸，只在封口回读适配物理附件。
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let physical = (ctx.width, ctx.height);
    let pixels = draw::capture(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    assert_eq!(pixels.len(), physical.0 as usize * physical.1 as usize * 4);
    pixels
}
fn save(output: &str, name: &str, ctx: &UIRenderContext, pixels: &[u8]) {
    image::save_buffer(
        Path::new(output).join(name),
        pixels,
        (ctx.width as f32 * ctx.scale_factor) as u32,
        (ctx.height as f32 * ctx.scale_factor) as u32,
        image::ColorType::Rgba8,
    )
    .unwrap();
}

fn assert_tooltip_bounds(ctx: &UIRenderContext) -> serde_json::Value {
    let (mut shapes, mut glyphs) = (0, 0);
    let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
    let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for segment in ctx.ordered_render_segments().into_iter().filter(|segment| {
        // Dock沿原POPOVER层绘制Tooltip，再由原Tooltip加自身相对层级。
        segment.z_index >= crate::RenderLayer::TOOLTIP.z_index()
    }) {
        let shape =
            &ctx.shape_renderer.indices[segment.shape.start as usize..segment.shape.end as usize];
        let text =
            &ctx.text_renderer.data.indices[segment.text.start as usize..segment.text.end as usize];
        shapes += shape.len();
        glyphs += text.len();
        for position in shape
            .iter()
            .map(|index| ctx.shape_renderer.vertices[*index as usize].position)
            .chain(
                text.iter()
                    .map(|index| ctx.text_renderer.data.vertices[*index as usize].position),
            )
        {
            assert!(
                position[0] >= -0.01
                    && position[0] <= ctx.width as f32 + 0.01
                    && position[1] >= -0.01
                    && position[1] <= ctx.height as f32 + 0.01,
                "不能靠GPU scissor隐藏提示溢出逻辑窗口：{position:?}"
            );
            min_x = min_x.min(position[0]);
            min_y = min_y.min(position[1]);
            max_x = max_x.max(position[0]);
            max_y = max_y.max(position[1]);
        }
    }
    assert!(shapes > 0 && glyphs > 0, "必须有真实提示正文形状和字形几何");
    serde_json::json!({"shape_index_count":shapes,"text_index_count":glyphs,
        "logical_geometry_bounds":[min_x,min_y,max_x,max_y]})
}

#[test]
#[ignore = "需要真实 GPU；显式审查 Dock 标题动作 hover/按下/取消及 DPI"]
fn dock_header_actions_visual_capture() {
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
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut records = Vec::new();
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.),
        ("dark", crate::editor_dark_theme(), 1.),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
    ] {
        crate::set_theme(theme.clone());
        let mut dock = DockLayout::new(Rect::new(24., 24., 640., 160.))
            .with_root(DockNode::new_panel(
                "panel".into(),
                crate::DockPanelTab::new("terminal", "终端"),
            ))
            .with_tab_presentation_policy(|_| DockTabPresentation::Panel);
        dock.set_header_actions(|_| {
            vec![
                DockHeaderAction {
                    command: "terminal/new",
                    icon: "codicon:add",
                    tooltip: "新建PowerShell终端",
                    source_token: None,
                },
                DockHeaderAction {
                    command: "terminal/close",
                    icon: "codicon:trash",
                    tooltip: "终止当前终端",
                    source_token: None,
                },
            ]
        });
        dock.layout();
        let mut runtime = UiRuntime::new(dock);
        let mut ctx = UIRenderContext::new_with_scale_factor(
            700,
            220,
            scale,
            theme.clone(),
            device.clone(),
            queue.clone(),
        )
        .unwrap();
        let normal = frame(&mut runtime, &mut ctx, &device, &queue);
        save(
            &output,
            &format!("dock-header-{name}-normal.png"),
            &ctx,
            &normal,
        );
        let point = Point::new(554., 40.);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        let hover = frame(&mut runtime, &mut ctx, &device, &queue);
        let tooltip = assert_tooltip_bounds(&ctx);
        save(
            &output,
            &format!("dock-header-{name}-hover.png"),
            &ctx,
            &hover,
        );
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        let pressed = frame(&mut runtime, &mut ctx, &device, &queue);
        assert_tooltip_bounds(&ctx);
        save(
            &output,
            &format!("dock-header-{name}-pressed.png"),
            &ctx,
            &pressed,
        );
        let changed = hover
            .as_chunks::<4>()
            .0
            .iter()
            .zip(pressed.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > 100, "{name}按下反馈必须真实可见");
        runtime.dispatch_event(&UiEvent::pointer_leave());
        runtime.dispatch_event(&UiEvent::pointer_up(point));
        let cancelled = frame(&mut runtime, &mut ctx, &device, &queue);
        save(
            &output,
            &format!("dock-header-{name}-cancelled.png"),
            &ctx,
            &cancelled,
        );
        assert_eq!(normal, cancelled, "{name}取消后须恢复原像素");
        let dock = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<DockLayout>()
            .unwrap();
        assert!(dock.take_header_commands().is_empty());
        records.push(
            serde_json::json!({"case":name,"scale":scale,"pressed_changed_pixels":changed,
                "logical_size":[ctx.width,ctx.height],
                "physical_size":[(ctx.width as f32*scale) as u32,(ctx.height as f32*scale) as u32],
                "tooltip":tooltip}),
        );
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(
        Path::new(&output).join("dock-header-actions.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"adapter":format!("{:?}",adapter.get_info()),"backend":backend,
            "scope":"原Dock离屏UI像素，不含原生输入/PTY/全部工作台", "cases":records}),
        )
        .unwrap(),
    )
    .unwrap();
}
