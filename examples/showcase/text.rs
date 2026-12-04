//! Complex text and internationalization showcase.

use super::layout_helpers::*;
use xor_ui::TypographyText;
use xor_ui::layout::VBox;

pub struct TextShowcase {
    pub container: VBox,
}

impl TextShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Text & internationalization",
            "One FontSystem shapes, measures, falls back, and rasterizes text for game and application UI.",
        );

        let mut latin = create_example_section(
            "OpenType shaping",
            "Kerning and ligatures are resolved before layout and use the same glyph run during rendering.",
        );
        latin.add_child(sample("AVATAR — office affinity — ffi → final", 20.0));
        container.add_child(Box::new(latin));

        let mut scripts = create_example_section(
            "Fallback and combining scripts",
            "The platform font database selects a usable face per script without a component-owned font path.",
        );
        scripts.add_child(sample("中文排版 · 日本語 · 한국어 · हिन्दी · ไทย", 20.0));
        scripts.add_child(sample("Graphemes: e\u{301} · A\u{30a} · क्ष · 👩🏽‍💻", 20.0));
        container.add_child(Box::new(scripts));

        let mut bidi = create_example_section(
            "Bidirectional layout",
            "Mixed left-to-right and right-to-left runs preserve logical source ranges and visual order.",
        );
        bidi.add_child(sample("Xor UI 2026 — مرحبًا بالعالم — Game Editor", 20.0));
        bidi.add_child(sample("واجهة ألعاب احترافية — Xor UI — גרסת פיתוח", 20.0));
        container.add_child(Box::new(bidi));

        let mut emoji = create_example_section(
            "Color glyphs",
            "Color emoji use the same glyph atlas contract as monochrome text and preserve alpha.",
        );
        emoji.add_child(sample("Game UI states: 🎮 ⚔️ 🛡️ ❤️ 🚀 🌍", 28.0));
        container.add_child(Box::new(emoji));

        container.layout_children();
        Self { container }
    }
}

fn sample(text: &str, font_size: f32) -> Box<dyn xor_ui::Component> {
    Box::new(
        TypographyText::new(text)
            .font_size(font_size)
            .with_size(760.0, font_size * 1.6)
            .with_color(ShowcasePalette::TEXT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_showcase_sections_stack_in_the_shared_showcase_layout() {
        let showcase = TextShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(rects.len() >= 5);
        assert!(rects.windows(2).all(|pair| pair[1].y > pair[0].y));
    }
}
