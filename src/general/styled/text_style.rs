//! 验证样式进入真实字体缓存，并保持正文裁剪及覆盖层语义。

use super::*;
use crate::core::font::FontTextStyle;
use crate::core::{CssFontFamily, FontWeight};

#[test]
fn styled_text_renders_real_bold_and_monospace_glyphs() {
    for (family, weight) in [
        (CssFontFamily::SansSerif, FontWeight::Bold),
        (CssFontFamily::Monospace, FontWeight::Normal),
    ] {
        let mut ctx = UIRenderContext::new_headless(240, 80, Theme::light());
        let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
        let style = FontTextStyle::from_css(Some(family), Some(weight));
        let text = "iiiiWWWW";
        let shaped = fonts.shape_styled_at_scale(text, 16.0, 1.0, style);
        let plain = fonts.shape_text(text, 16.0);
        // 只放入真实目标字体字形；漏传样式时旧默认字体无法取到缓存。
        assert_ne!(shaped.glyphs[0].cache_key, plain.glyphs[0].cache_key);
        for glyph in &shaped.glyphs {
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
        let mut label = StyledText::new(text)
            .position(20.0, 15.0)
            .baseline(TextBaseline::Middle)
            .overlay(true)
            .style(
                StyleProps::new()
                    .size(32.0, 28.0)
                    .font_size(16.0)
                    .font_family(family)
                    .font_weight(weight),
            );
        label.update_transform(&Transform2D::identity());
        ctx.occlude_text_rect(Rect::new(0.0, 0.0, 240.0, 80.0));
        Component::render(&mut label, &mut ctx);
        assert!(!ctx.text_renderer.data.vertices.is_empty());
        for vertex in &ctx.text_renderer.data.vertices {
            assert!((20.0..=52.0).contains(&vertex.position[0]));
            assert!((15.0..=43.0).contains(&vertex.position[1]));
        }
        assert!(ctx.current_clip().is_none());
    }
}
