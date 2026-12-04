//! Canvas文字测量与重放使用同一字体/回退规则，测量不写显示列表。

use super::Canvas2DContext;

impl Canvas2DContext {
    /// 按当前字体大小读取文本宽度（逻辑像素），供气泡和命中范围使用。
    pub fn measure_text_width(&self, text: &str) -> f32 {
        crate::core::font::FontSystem::shared().map_or_else(
            |_| {
                text.chars()
                    .map(|ch| {
                        crate::core::renderer::fallback_text_advance(ch, self.state.font_size)
                    })
                    .sum()
            },
            |fonts| fonts.shape_text(text, self.state.font_size).width,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TextAlign, TextBaseline, Theme, UIRenderContext};
    #[test]
    fn canvas_measurement_matches_renderer_for_chinese_and_does_not_record_commands() {
        let mut canvas = Canvas2DContext::new(64);
        let render = UIRenderContext::new_headless(640, 480, Theme::light());
        for size in [12.0, 20.0] {
            canvas.set_text_style(size, TextAlign::Center, TextBaseline::Middle);
            let before = canvas.stats();
            for text in ["请选择实体平面 · Esc取消", "WWii 中文", "e\u{301} 🧭"] {
                assert!(
                    (canvas.measure_text_width(text) - render.measure_text(text, size)).abs()
                        < 0.01
                );
            }
            assert_eq!(canvas.stats().commands, before.commands);
            assert_eq!(canvas.stats().version, before.version);
        }
    }
}
