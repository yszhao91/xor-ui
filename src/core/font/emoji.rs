//! 只对emoji显示簇优先选择彩色字体；其余文字沿原样式和整形Owner处理。
use super::*;
use unicode_properties::{EmojiStatus, UnicodeEmoji};

pub(super) fn set_text(
    buffer: &mut Buffer,
    system: &mut CosmicFontSystem,
    text: &str,
    attrs: &Attrs<'_>,
) {
    let spans = presentation_spans(text);
    let family = spans
        .iter()
        .any(|(_, color)| *color)
        .then(|| {
            ["Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji"]
                .into_iter()
                .find(|family| {
                    system
                        .db()
                        .query(&fontdb::Query {
                            families: &[fontdb::Family::Name(family)],
                            ..Default::default()
                        })
                        .is_some()
                })
        })
        .flatten();
    let Some(family) = family else {
        buffer.set_text(system, text, attrs, Shaping::Advanced, None);
        return;
    };
    // 原串只切属性区间，不插删字符；相邻普通簇合并，保留连字、双向与UTF-8来源。
    buffer.set_rich_text(
        system,
        spans.into_iter().map(|(span, color)| {
            let attributes = if color {
                attrs.clone().family(cosmic_text::Family::Name(family))
            } else {
                attrs.clone()
            };
            (span, attributes)
        }),
        attrs,
        Shaping::Advanced,
        None,
    );
}

fn presentation_spans(text: &str) -> Vec<(&str, bool)> {
    let mut spans = Vec::new();
    let mut start = 0;
    let mut previous = false;
    for (index, grapheme) in text.grapheme_indices(true) {
        let color = color_presentation(grapheme);
        if index != 0 && color != previous {
            spans.push((&text[start..index], previous));
            start = index;
        }
        previous = color;
    }
    if !text.is_empty() {
        spans.push((&text[start..], previous));
    }
    spans
}

fn color_presentation(grapheme: &str) -> bool {
    use unicode_properties::emoji::{
        is_emoji_presentation_selector, is_text_presentation_selector,
    };
    if grapheme.chars().any(is_text_presentation_selector) {
        return false;
    }
    let emoji = grapheme.chars().any(UnicodeEmoji::is_emoji_char);
    if !emoji {
        return false;
    }
    // VS16与键帽序列要求emoji；数字、©等默认文本字符不能因Emoji属性而全变彩色。
    grapheme.chars().any(is_emoji_presentation_selector)
        || grapheme.ends_with('\u{20e3}')
        || grapheme.chars().any(|character| {
            matches!(
                character.emoji_status(),
                EmojiStatus::EmojiPresentation
                    | EmojiStatus::EmojiPresentationAndModifierBase
                    | EmojiStatus::EmojiPresentationAndEmojiComponent
                    | EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent
            )
        })
}

#[cfg(test)]
#[path = "emoji_tests.rs"]
mod tests;
