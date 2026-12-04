//! 验证真实Unicode显示合同与同一字体服务，不依赖手写码点区间或固定字形号。
use super::*;

#[test]
fn presentation_respects_text_selectors_digits_and_complete_emoji_clusters() {
    for text in ["123#*", "©®™", "☺", "🎮\u{fe0e}", "A\u{fe0f}", "e\u{301}"] {
        assert!(!color_presentation(text), "{text:?}");
    }
    for text in ["🎮", "☺\u{fe0f}", "1\u{fe0f}\u{20e3}", "🇨🇳", "👩🏽‍🚀"] {
        assert!(color_presentation(text), "{text:?}");
    }
    let text = "office אבג\n👩🏽‍🚀 123 © ☺\u{fe0f}!";
    let spans = presentation_spans(text);
    assert_eq!(
        spans.iter().map(|(text, _)| *text).collect::<String>(),
        text
    );
    assert_eq!(spans[0], ("office אבג\n", false));
    assert!(spans.contains(&("👩🏽‍🚀", true)));
    assert!(spans.contains(&(" 123 © ", false)));
    assert!(presentation_spans("").is_empty());
}

#[test]
fn mixed_text_keeps_original_ranges_and_color_after_shaping() {
    let fonts = FontSystem::new().expect("system font database");
    let text = "office אבג\n🎮 123 ©";
    let shaped = fonts.shape_text(text, 24.0);
    assert!(shaped.has_rtl);
    let start = text.find('🎮').unwrap();
    let glyph = shaped
        .glyphs
        .iter()
        .find(|glyph| glyph.source_range.start == start)
        .unwrap();
    assert_eq!(glyph.source_range, start..start + '🎮'.len_utf8());
    assert_eq!(glyph.line_index, 1);
    assert!(fonts.rasterize(glyph).unwrap().is_color);
    for glyph in &shaped.glyphs {
        assert!(text.is_char_boundary(glyph.source_range.start));
        assert!(text.is_char_boundary(glyph.source_range.end));
        if text[glyph.source_range.clone()]
            .chars()
            .any(|ch| ch.is_ascii_digit() || ch == '©')
        {
            assert!(!fonts.rasterize(glyph).unwrap().is_color);
        }
    }
}
