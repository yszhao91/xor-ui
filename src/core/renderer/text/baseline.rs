//! 字体基线公共入口，终端与字符网格复用原字形管线。
use super::*;
impl UIRenderContext {
    /// 按字体字母基线绘制左对齐富文本。等宽字符网格以同一基线放置各单元，
    /// 保留下伸部的位置；不会像按墨迹顶部逐字对齐那样让终端字符上下跳动。
    pub fn draw_styled_text_at_baseline(
        &mut self,
        text: &str,
        pos: Point,
        color: [f32; 4],
        font_size: f32,
        style: crate::core::font::FontTextStyle,
    ) {
        self.draw_text_with_anchor(
            text,
            pos,
            TextPaint {
                align: crate::core::TextAlign::Left,
                baseline: crate::core::TextBaseline::Top,
                color,
                font_size,
                style,
            },
            true,
            true,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_monospace_glyphs_fit_terminal_cell_without_losing_raster_rows() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(800, 80, scale, Theme::light());
            let fonts = ctx.text_renderer.font_system.clone().unwrap();
            let style = crate::core::font::FontTextStyle {
                monospace: true,
                ..Default::default()
            };
            for ch in "PSD:\\Projects\\xyzg0123456789".chars() {
                let text = ch.to_string();
                let shaped = fonts.shape_styled_at_scale(&text, 14.0, scale, style);
                let raster = fonts.rasterize(&shaped.glyphs[0]).unwrap();
                ctx.text_renderer.insert_test_glyph(
                    ch,
                    GlyphInfo {
                        uv: [0.0, 0.0, 0.1, 0.1],
                        offset_x: raster.offset_x as f32,
                        offset_y: raster.offset_y as f32,
                        width: raster.width as f32,
                        height: raster.height as f32,
                        is_color: false,
                    },
                );
                ctx.clear();
                ctx.push_clip(Rect::new(0.0, 4.0, 8.4, 19.0));
                ctx.draw_styled_text_at_baseline(
                    &text,
                    Point::new(0.0, 18.0),
                    [1.0; 4],
                    14.0,
                    style,
                );
                ctx.pop_clip();
                let min = ctx
                    .text_renderer
                    .data
                    .vertices
                    .iter()
                    .map(|v| v.position[1])
                    .fold(f32::INFINITY, f32::min);
                let max = ctx
                    .text_renderer
                    .data
                    .vertices
                    .iter()
                    .map(|v| v.position[1])
                    .fold(f32::NEG_INFINITY, f32::max);
                assert!(
                    ((max - min) - raster.height as f32 / scale).abs() < 0.0001,
                    "字形 {ch} 在 {scale} 倍 DPI 的垂直像素不能被单元格裁掉"
                );
            }
        }
    }
    #[test]
    fn alphabetic_anchor_preserves_descenders_in_separate_cells() {
        let mut ctx = UIRenderContext::new_headless(160, 80, Theme::light());
        for (ch, offset, height) in [('A', -10.0, 10.0), ('g', -7.0, 11.0)] {
            ctx.text_renderer.insert_test_glyph(
                ch,
                GlyphInfo {
                    uv: [0.0, 0.0, 0.1, 0.1],
                    offset_x: 0.0,
                    offset_y: offset,
                    width: 8.0,
                    height,
                    is_color: false,
                },
            );
        }
        let style = crate::core::font::FontTextStyle {
            monospace: true,
            ..Default::default()
        };
        ctx.draw_styled_text_at_baseline("A", Point::new(10.0, 30.0), [1.0; 4], 14.0, style);
        let upper = ctx
            .text_renderer
            .data
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::NEG_INFINITY, f32::max);
        ctx.clear();
        ctx.draw_styled_text_at_baseline("g", Point::new(10.0, 30.0), [1.0; 4], 14.0, style);
        let descender = ctx
            .text_renderer
            .data
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert_eq!(upper, 30.0);
        assert_eq!(descender, 34.0);
    }
}
