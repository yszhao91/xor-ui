//! 实际字体/纹理/生产 Shader 容量与裁剪回归；只显式运行一次 GPU 合同。
use super::{UIRenderContext, draw};
use crate::core::renderer::{GlyphUpload, RenderLayer};
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{Point, Rect, Theme};
use std::sync::Arc;

fn text(ctx: &mut UIRenderContext, value: &str, x: f32) {
    ctx.draw_text(
        value,
        Point::new(x, 10.0),
        TextAlign::Left,
        TextBaseline::Top,
        [1.0; 4],
        18.0,
    );
}

#[test]
#[ignore = "需要真实 GPU；实际字体单图集扩容后原像素及边界 Shader 回读"]
fn text_atlas_growth_preserves_prior_frame_quads_pixels_and_clipped_uv() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let mut ctx = UIRenderContext::new_with_scale_factor(
        96,
        48,
        1.0,
        Theme::light(),
        Arc::clone(&device),
        Arc::clone(&queue),
    )
    .unwrap();
    let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
    let a = fonts.shape_text_at_scale("A", 18.0, 1.0);
    let glyph = fonts.rasterize(&a.glyphs[0]).unwrap();
    // 使用仅容纳首个真实字形的原单图集，保证下一种字形触发真实 GPU 扩容。
    let (width, height) = (glyph.width + 2, glyph.height + 2);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas capacity boundary contract"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    ctx.text_renderer.font_view = Some(Arc::new(texture.create_view(&Default::default())));
    ctx.text_renderer.font_texture = Some(Arc::new(texture));
    ctx.text_renderer.texture_width = width;
    ctx.text_renderer.texture_height = height;
    ctx.with_render_layer(RenderLayer::POPOVER, |ctx| text(ctx, "A", 8.0));
    let original = ctx.text_renderer.data.vertices.clone();
    let old_view = ctx.text_renderer.font_view.as_ref().unwrap().clone();
    let before = draw::capture(&device, &queue, &ctx);
    assert!(before.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 16));
    ctx.with_render_layer(RenderLayer::BASE, |ctx| text(ctx, "B", 55.0));
    assert!(ctx.text_renderer.texture_height > height);
    assert!(!Arc::ptr_eq(
        &old_view,
        ctx.text_renderer.font_view.as_ref().unwrap()
    ));
    assert!(
        ctx.text_renderer
            .glyph_cache
            .contains_key(&a.glyphs[0].cache_key)
    );
    let factors = [
        width as f32 / ctx.text_renderer.texture_width as f32,
        height as f32 / ctx.text_renderer.texture_height as f32,
    ];
    for (old, new) in original.iter().zip(&ctx.text_renderer.data.vertices) {
        assert_eq!(old.position, new.position);
        for (axis, factor) in factors.iter().enumerate() {
            assert!((old.uv[axis] * factor - new.uv[axis]).abs() < 0.00001);
        }
    }
    let after = draw::capture(&device, &queue, &ctx);
    // 旧字形像素必须完全一致，不能仅通过缓存数量/模拟布局证明 GPU 正确。
    for row in 0..48 {
        let start = row * 96 * 4;
        assert_eq!(
            &before[start..start + 40 * 4],
            &after[start..start + 40 * 4]
        );
    }
    assert!(ctx.text_renderer.atlas_capacity_error().is_none());
    let uv = ctx.text_renderer.data.vertices.clone();
    let c = fonts.shape_text_at_scale("C", 18.0, 1.0);
    let oversized = device.limits().max_texture_dimension_2d + 1;
    ctx.text_renderer.cache_glyph(
        &queue,
        GlyphUpload {
            key: c.glyphs[0].cache_key,
            pixels: &vec![255; oversized as usize * 4],
            width: oversized,
            height: 1,
            offset_x: 0,
            offset_y: 0,
            is_color: false,
        },
    );
    assert!(ctx.text_renderer.atlas_capacity_error().is_some());
    assert_eq!(uv.len(), ctx.text_renderer.data.vertices.len());
    for (old, new) in uv.iter().zip(&ctx.text_renderer.data.vertices) {
        assert_eq!(old.uv, new.uv);
    }
    // 同一生产文字入口和 Shader：切半字形后的纹理采样应与原图可见半边一致。
    ctx.clear();
    ctx.push_clip(Rect::new(12.0, 0.0, 4.0, 48.0));
    text(&mut ctx, "A", 8.0);
    let clipped = draw::capture(&device, &queue, &ctx);
    for row in 0..48 {
        for col in 0..40 {
            let offset = (row * 96 + col) * 4;
            if (12..16).contains(&col) {
                assert_eq!(&before[offset..offset + 4], &clipped[offset..offset + 4]);
            } else {
                assert_eq!(&clipped[offset..offset + 3], &[0, 0, 0]);
            }
        }
    }
}
