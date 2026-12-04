//! 有界完整字素换行；前缀搜索只借同Owner原text_fit核，不解释CJK或UTF-8。
use super::fit_prefix_by;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WrappedLines {
    pub(crate) lines: Vec<String>,
    pub(crate) truncated: bool,
}

/// width是逻辑字体advance；最后可见行明确省略，不承诺完整UAX14单词断行。
pub(crate) fn wrap_text_by(
    text: &str,
    width: f32,
    max_lines: usize,
    max_source_bytes: usize,
    mut measure: impl FnMut(&str) -> f32,
) -> WrappedLines {
    let mut out = WrappedLines {
        lines: Vec::new(),
        truncated: false,
    };
    if text.is_empty() {
        return out;
    }
    if !width.is_finite() || width <= 0. || max_lines == 0 {
        out.truncated = true;
        return out;
    }
    let marker = measure("…");
    if !marker.is_finite() || marker > width {
        out.truncated = true;
        return out;
    }
    // 库给出的完整字素边界；超长单个簇可能需线性观察，但不分割或复制该簇。
    let (source, capped) = if text.len() > max_source_bytes {
        let end = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .take_while(|i| *i <= max_source_bytes)
            .last()
            .unwrap_or(0);
        (&text[..end], true)
    } else {
        (text, false)
    };
    let mut paragraphs = source.split('\n').peekable();
    while let Some(paragraph) = paragraphs.next() {
        // 只把真正CRLF中的CR视为换行；末尾独立CR仍归原字体处理。
        let mut remaining = if paragraphs.peek().is_some() {
            paragraph.strip_suffix('\r').unwrap_or(paragraph)
        } else {
            paragraph
        };
        loop {
            let last_slot = out.lines.len() + 1 == max_lines;
            let more_paragraphs = paragraphs.peek().is_some();
            let window = line_window(remaining, width, &mut measure);
            let complete = window.len() == remaining.len() && measure(window) <= width;
            if complete {
                if (last_slot && more_paragraphs) || (!more_paragraphs && capped) {
                    let marked = format!("{remaining}…");
                    out.lines
                        .push(fit_prefix_by(&marked, width, "…", &mut measure));
                    out.truncated = true;
                    return out;
                }
                out.lines.push(remaining.to_owned());
                break;
            }
            let suffix = if last_slot { "…" } else { "" };
            let fitted = fit_prefix_by(window, width, suffix, &mut measure);
            if last_slot || fitted.is_empty() {
                out.lines.push(if fitted.is_empty() {
                    "…".into()
                } else {
                    fitted
                });
                out.truncated = true;
                return out;
            }
            // fitted由原完整字素核返回，借源推进；不会每行复制/测量整段剩余正文。
            remaining = remaining.strip_prefix(&fitted).expect("原前缀核保源前缀");
            out.lines.push(fitted);
        }
    }
    out
}

fn line_window<'a>(text: &'a str, width: f32, measure: &mut impl FnMut(&str) -> f32) -> &'a str {
    let mut stops = text
        .grapheme_indices(true)
        .map(|(i, _)| i)
        .skip(1)
        .chain(std::iter::once(text.len()));
    let mut batch = 1usize;
    loop {
        let mut end = 0;
        for _ in 0..batch {
            let Some(next) = stops.next() else {
                return text;
            };
            end = next;
        }
        if end == text.len() || measure(&text[..end]) > width {
            return &text[..end];
        }
        batch = batch.saturating_mul(2).min(text.len().saturating_add(1));
    }
}

#[cfg(test)]
mod tests;
