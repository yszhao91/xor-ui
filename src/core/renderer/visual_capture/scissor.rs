//! 真实GPU确认跨越滚动区边界的输入背景、描边和图标不污染固定栏。
use super::{UIRenderContext, draw};
use crate::core::{Rect, RenderLayer, Theme};
use std::sync::Arc;

#[test]
#[ignore = "需要真实GPU；滚动边界与独立弹层的生产Shader像素回读"]
fn gpu_scissor_clips_partial_fields_images_and_restores_popup_at_all_dpi() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    for scale in [1.0, 1.5, 2.0] {
        for theme in [Theme::light(), Theme::dark()] {
            let mut ctx = UIRenderContext::new_with_scale_factor(
                (100.0 * scale) as u32,
                (100.0 * scale) as u32,
                scale,
                theme,
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            ctx.push_transform(10.0, 10.0);
            ctx.push_clip(Rect::new(0.0, 20.0, 80.0, 40.0));
            ctx.push_clip(Rect::new(0.0, 0.0, 80.0, 80.0));
            for rect in [
                Rect::new(0.0, 10.0, 30.0, 30.0),
                Rect::new(0.0, 50.0, 30.0, 30.0),
            ] {
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, [1.0; 4]);
                ctx.stroke_rounded_rect(rect, 4.0, 1.0, [1.0; 4], None);
            }
            let image = ctx.register_image(&[255; 16], 2, 2).unwrap();
            assert!(ctx.draw_image(image, Rect::new(50.0, 10.0, 20.0, 70.0), [1.0; 4]));
            ctx.with_render_layer(RenderLayer::POPOVER, |ctx| {
                ctx.with_popup_clip(|ctx| {
                    ctx.fill_rounded_rect(
                        Rect::new(35.0, 10.0, 10.0, 10.0),
                        10.0,
                        10.0,
                        0.0,
                        [1.0; 4],
                    );
                })
            });
            ctx.pop_clip();
            ctx.pop_clip();
            ctx.fill_rounded_rect(Rect::new(35.0, 75.0, 10.0, 10.0), 10.0, 10.0, 0.0, [1.0; 4]);
            let pixels = draw::capture(&device, &queue, &ctx);
            let rgb = |x: f32, y: f32| {
                let offset = (((y * scale) as u32 * ctx.width + (x * scale) as u32) * 4) as usize;
                &pixels[offset..offset + 3]
            };
            for x in [20.0, 65.0] {
                for y in [25.0, 75.0] {
                    assert_eq!(rgb(x, y), [0, 0, 0], "越界 scale={scale} x={x} y={y}");
                }
                for y in [35.0, 65.0] {
                    assert_eq!(rgb(x, y), [255; 3], "内部必须保留");
                }
            }
            assert_eq!(rgb(50.0, 25.0), [255; 3], "弹层可越过滚动区");
            assert_eq!(rgb(50.0, 90.0), [255; 3], "固定栏恢复全窗口裁切");
        }
    }
}
