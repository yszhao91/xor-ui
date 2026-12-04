//! 原Runtime生成提示几何与GPU回读边界；不以窗口scissor隐藏气泡溢出。
use super::{fixture::*, *};
use crate::core::renderer::GlyphInfo;

/// 只读已经封口的原Tooltip层索引，形状和字形都必须处于逻辑窗口。
pub(super) fn assert_geometry(ctx: &UIRenderContext) -> Option<Rect> {
    let (mut shapes, mut glyphs) = (0, 0);
    let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
    let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for segment in ctx
        .ordered_render_segments()
        .into_iter()
        .filter(|segment| segment.z_index >= crate::RenderLayer::TOOLTIP.z_index())
    {
        let shape =
            &ctx.shape_renderer.indices[segment.shape.start as usize..segment.shape.end as usize];
        let text =
            &ctx.text_renderer.data.indices[segment.text.start as usize..segment.text.end as usize];
        shapes += shape.len();
        glyphs += text.len();
        for position in ctx
            .shape_renderer
            .indexed_positions_for_test(segment.shape.clone())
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
                "原Tooltip几何越出逻辑窗口，不能靠附件裁剪：{position:?}"
            );
            left = left.min(position[0]);
            top = top.min(position[1]);
            right = right.max(position[0]);
            bottom = bottom.max(position[1]);
        }
    }
    if shapes == 0 && glyphs == 0 {
        return None;
    }
    assert!(shapes > 0 && glyphs > 0, "原提示必须实际生成正文形状和字形");
    Some(Rect::new(left, top, right - left, bottom - top))
}

/// 实际附件须容纳完整逻辑提示，且边界内可读到原主题正文与不透明背景像素。
pub(super) fn assert_pixels(ctx: &UIRenderContext, pixels: &[u8], bounds: Rect) {
    assert_eq!(pixels.len(), ctx.width as usize * ctx.height as usize * 4);
    let scale = ctx.scale_factor;
    let left = (bounds.x * scale).floor() as u32;
    let top = (bounds.y * scale).floor() as u32;
    let right = (bounds.right() * scale).ceil() as u32;
    let bottom = (bounds.bottom() * scale).ceil() as u32;
    assert!(right <= ctx.width && bottom <= ctx.height && left < right && top < bottom);
    let near = |pixel: &[u8], color: [f32; 4]| {
        pixel[3] >= 250 && (0..3).all(|i| (pixel[i] as f32 - color[i] * 255.0).abs() <= 12.0)
    };
    let (mut fill, mut text) = (0, 0);
    for y in top..bottom {
        for x in left..right {
            let index = ((y * ctx.width + x) * 4) as usize;
            let pixel = &pixels[index..index + 4];
            fill += usize::from(near(pixel, ctx.theme.colors.bg_popover));
            text += usize::from(near(pixel, ctx.theme.colors.text_primary));
        }
    }
    assert!(
        fill > 16 && text > 3,
        "真实提示回读缺背景或正文：fill={fill} text={text}"
    );
}

fn seed_glyphs(ctx: &mut UIRenderContext, title: &str) {
    let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
    for glyph in &fonts
        .shape_text_at_scale(&format!("{title}…"), 13.0, ctx.scale_factor)
        .glyphs
    {
        if let Some(raster) = fonts.rasterize(glyph) {
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [0.0, 0.0, 1.0, 1.0],
                    offset_x: raster.offset_x as f32,
                    offset_y: raster.offset_y as f32,
                    width: raster.width as f32,
                    height: raster.height as f32,
                    is_color: raster.is_color,
                },
            );
        }
    }
}

#[test]
fn ai_tooltip_original_runtime_anchor_stays_in_logical_window_at_all_dpi() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for (width, height) in [(140.0, 250.0), (320.0, 600.0)] {
                for offset in [crate::Point::new(0.0, 0.0), crate::Point::new(24.0, 12.0)] {
                    let (mut runtime, _) = fixture(width, height);
                    root(&mut runtime)
                        .transform
                        .set_position(offset.x, offset.y);
                    root(&mut runtime).update_transform(&Transform2D::identity());
                    for action in ["send", "more"] {
                        let panel = bounds_for(&mut runtime, "ai_assistant");
                        let local = if action == "send" {
                            geometry::send_rect(panel)
                        } else {
                            geometry::more_rect(panel)
                        };
                        let anchor = root(&mut runtime).transform.local_rect_to_world(local);
                        runtime.dispatch_event(&crate::UiEvent::pointer_move(crate::Point::new(
                            anchor.x + anchor.width / 2.0,
                            anchor.y + anchor.height / 2.0,
                        )));
                        assert_eq!(hovered(&mut runtime, "ai_assistant"), Some(action));
                        let title = root(&mut runtime).read_state(|state| {
                            state
                                .ai_transcript
                                .workbench
                                .actions
                                .all()
                                .iter()
                                .find_map(|toolbar| {
                                    toolbar
                                        .items
                                        .iter()
                                        .find(|item| item.key == action)
                                        .map(|item| item.tooltip_text().to_owned())
                                })
                                .unwrap()
                        });
                        let mut ctx = UIRenderContext::new_headless_with_scale_factor(
                            1200,
                            900,
                            scale,
                            theme.clone(),
                        );
                        seed_glyphs(&mut ctx, &title);
                        runtime.render(&mut ctx);
                        let bounds = assert_geometry(&ctx).expect("真实原控件hover必须有Tooltip");
                        assert!(bounds.width > 44.0, "不能裁小提示掩盖窗口边界");
                        assert!(bounds.right() <= 1188.01, "保留原Tooltip的窗口边距");
                        assert!(
                            bounds.bottom() <= anchor.y + 0.01,
                            "Top提示必须锚定真实按钮上方：{bounds:?} / {anchor:?}"
                        );
                        assert!(root(&mut runtime).take_host_commands().is_empty());
                    }
                }
            }
        }
    }
}
