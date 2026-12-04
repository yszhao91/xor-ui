//! 沿原UI Pass与原Runtime回读，不注入字形UV、不替换作者或Tooltip。
use super::*;
use crate::editor::workbench::panels::ai::header::responsive_tests::{
    pixels::{changed, frame, save},
    tooltip_edges,
};
use std::{path::PathBuf, sync::Arc};

#[test]
#[ignore = "需要真实DX12 GPU；导出Context两宽度/明暗/四DPI原始图"]
fn ai_context_chip_visual_capture() {
    let output = PathBuf::from(std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("独占图像目录"));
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
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for width in [140.0, 720.0] {
                let (mut runtime, _, title, chip) = prepare(width);
                let before = original(&mut runtime);
                let mut ctx = UIRenderContext::new_with_scale_factor(
                    (1200.0 * scale) as u32,
                    (900.0 * scale) as u32,
                    scale,
                    theme.clone(),
                    device.clone(),
                    queue.clone(),
                )
                .unwrap();
                let idle = frame(&mut runtime, &mut ctx, &device, &queue);
                runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
                    chip.x + 10.0,
                    chip.y + 8.0,
                )));
                let hover = frame(&mut runtime, &mut ctx, &device, &queue);
                let bounds = tooltip_edges::assert_geometry(&ctx).expect("原Context Tooltip");
                assert!(changed(&idle, &hover, &ctx, bounds) > 4);
                let fonts = ctx.text_renderer.font_system.clone().unwrap();
                let expected = fonts
                    .shape_text_at_scale(&title, 13.0, scale)
                    .glyphs
                    .iter()
                    .filter(|glyph| {
                        fonts
                            .rasterize(glyph)
                            .is_some_and(|raster| raster.width > 0 && raster.height > 0)
                    })
                    .count();
                let actual = ctx
                    .ordered_render_segments()
                    .into_iter()
                    .filter(|segment| segment.z_index >= crate::RenderLayer::TOOLTIP.z_index())
                    .map(|segment| (segment.text.end - segment.text.start) as usize / 6)
                    .sum::<usize>();
                assert_eq!(actual, expected, "GPU原帧必须保完整标题全部实际字形");
                assert_eq!(original(&mut runtime), before);
                assert!(root(&mut runtime).take_host_commands().is_empty());
                let name = format!("context-{theme_name}-{scale}-{width}");
                save(&output, &format!("{name}-idle.png"), &ctx, &idle);
                save(&output, &format!("{name}-hover.png"), &ctx, &hover);
                runtime.dispatch_event(&UiEvent::pointer_leave());
                let left = frame(&mut runtime, &mut ctx, &device, &queue);
                assert_eq!(changed(&idle, &left, &ctx, bounds), 0);
                save(&output, &format!("{name}-leave.png"), &ctx, &left);
                records.push(serde_json::json!({
                    "case":name,"scale":scale,"width":width,"full_title":title,
                    "chip":[chip.x,chip.y,chip.width,chip.height],
                    "tooltip":[bounds.x,bounds.y,bounds.width,bounds.height],
                    "original_glyphs":expected,"drawn_glyphs":actual
                }));
            }
        }
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    crate::reset_theme();
    std::fs::write(
        output.join("context-chips.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter":format!("{:?}",adapter.get_info()),"cases":records,
            "scope":"original UI Runtime/pass only; title fits existing single-line tooltip; no native physical input or arbitrary-length title acceptance"
        }))
        .unwrap(),
    )
    .unwrap();
}
