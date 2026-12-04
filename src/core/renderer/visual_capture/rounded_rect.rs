//! 共用圆角填充通过实际生产Shader的平直边像素合同。
use super::{UIRenderContext, draw};
use crate::core::{Rect, Theme};
use std::sync::Arc;

#[test]
#[ignore = "需要真实 GPU；单次圆角填充几何与生产 Shader 像素回读"]
fn rounded_fill_production_shader_keeps_horizontal_and_vertical_edges_at_all_dpi() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    for scale in [1.0, 1.5, 2.0] {
        let width = (96.0 * scale) as u32;
        let height = (48.0 * scale) as u32;
        let mut ctx = UIRenderContext::new_with_scale_factor(
            width,
            height,
            scale,
            Theme::light(),
            Arc::clone(&device),
            Arc::clone(&queue),
        )
        .unwrap();
        for (rect, radius) in [
            (Rect::new(8.0, 8.0, 64.0, 20.0), 4.0),
            (Rect::new(8.0, 8.0, 64.0, 8.0), 400.0),
        ] {
            ctx.clear();
            ctx.fill_rounded_rect(rect, rect.width, rect.height, radius, [1.0; 4]);
            let pixels = draw::capture(&device, &queue, &ctx);
            let radius = radius.min(rect.width / 2.0).min(rect.height / 2.0);
            let top = (rect.y * scale) as u32;
            let bottom = ((rect.y + rect.height) * scale) as u32 - 1;
            let left = (rect.x * scale) as u32;
            let right = ((rect.x + rect.width) * scale) as u32 - 1;
            let rgb = |x: u32, y: u32| {
                &pixels[((y * width + x) * 4) as usize..((y * width + x) * 4 + 3) as usize]
            };
            for x in ((rect.x + radius + 1.0) * scale).ceil() as u32
                ..((rect.x + rect.width - radius - 1.0) * scale).floor() as u32
            {
                assert_eq!(rgb(x, top), [255, 255, 255], "top edge scale={scale} x={x}");
                assert_eq!(
                    rgb(x, bottom),
                    [255, 255, 255],
                    "bottom edge scale={scale} x={x}"
                );
                assert_eq!(rgb(x, top - 1), [0, 0, 0]);
                assert_eq!(rgb(x, bottom + 1), [0, 0, 0]);
            }
            for y in ((rect.y + radius + 1.0) * scale).ceil() as u32
                ..((rect.y + rect.height - radius - 1.0) * scale).floor() as u32
            {
                assert_eq!(
                    rgb(left, y),
                    [255, 255, 255],
                    "left edge scale={scale} y={y}"
                );
                assert_eq!(
                    rgb(right, y),
                    [255, 255, 255],
                    "right edge scale={scale} y={y}"
                );
                assert_eq!(rgb(left - 1, y), [0, 0, 0]);
                assert_eq!(rgb(right + 1, y), [0, 0, 0]);
            }
        }
    }
}
