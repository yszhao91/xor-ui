//! 单行文字命中复用真实整形簇；组合字符与 emoji 内部不产生光标站点。
use super::ShapedText;
use unicode_segmentation::UnicodeSegmentation;
#[cfg(test)]
mod tests;

impl ShapedText {
    pub(crate) fn selection_carets(&self, text: &str) -> Vec<(usize, f32)> {
        let mut clusters = std::collections::BTreeMap::new();
        for glyph in &self.glyphs {
            let key = (glyph.source_range.start, glyph.source_range.end);
            let value = clusters.entry(key).or_insert((glyph.x, glyph.x, glyph.rtl));
            value.0 = value.0.min(glyph.x);
            value.1 = value.1.max(glyph.x + glyph.metrics.advance);
        }
        let boundaries: Vec<_> = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
            .collect();
        let mut carets = Vec::new();
        for ((start, end), (left, right, rtl)) in clusters {
            let first = boundaries.partition_point(|&i| i < start);
            let last = boundaries.partition_point(|&i| i <= end);
            let stops = &boundaries[first..last];
            for (index, byte) in stops.iter().enumerate() {
                let fraction = index as f32 / stops.len().saturating_sub(1).max(1) as f32;
                let x = if rtl {
                    right - fraction * (right - left)
                } else {
                    left + fraction * (right - left)
                };
                carets.push((*byte, x));
            }
        }
        if carets.is_empty() {
            carets.push((0, 0.0));
        }
        carets
    }
}
