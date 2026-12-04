//! 按实际字体度量收缩单行文字；保留完整字素和明确的省略标记。
use super::UIRenderContext;
use unicode_segmentation::UnicodeSegmentation;
mod wrap;
pub(crate) use wrap::wrap_text_by;

/// 将文字限制在给定逻辑宽度内；无可用宽度时不输出文字。
pub fn fit_text(ctx: &UIRenderContext, text: &str, width: f32, size: f32) -> String {
    fit_prefix_by(text, width, "…", |value| ctx.measure_text(value, size))
}

fn fit_prefix_by(
    text: &str,
    width: f32,
    suffix: &str,
    mut measure: impl FnMut(&str) -> f32,
) -> String {
    if !width.is_finite() || width <= 0.0 {
        return String::new();
    }
    if measure(text) <= width {
        return text.to_string();
    }
    if measure(suffix) > width {
        return String::new();
    }
    let boundaries: Vec<usize> = text
        .grapheme_indices(true)
        .map(|(index, _)| index)
        .collect();
    let (mut low, mut high) = (0, boundaries.len());
    // 二分完整字形串的宽度，避免逐字符拼接和形状测量退化成平方成本。
    while low < high {
        let mid = (low + high).div_ceil(2);
        let end = boundaries.get(mid).copied().unwrap_or(text.len());
        let candidate = format!("{}{suffix}", &text[..end]);
        if measure(&candidate) <= width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    let end = boundaries.get(low).copied().unwrap_or(text.len());
    format!("{}{suffix}", &text[..end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Theme;

    #[test]
    fn chinese_and_mixed_titles_fit_without_broken_characters() {
        let ctx = UIRenderContext::new_headless(320, 200, Theme::light());
        for text in [
            "摄影棚 HDR 照明与反射",
            "DamagedHelmet · 原件15452三角形",
            "👩‍🔬 e\u{301} 场景",
        ] {
            for width in [0.0, 4.0, 18.0, 60.0, 130.0] {
                let fitted = fit_text(&ctx, text, width, 12.0);
                assert!(ctx.measure_text(&fitted, 12.0) <= width);
                assert!(fitted == text || fitted.is_empty() || fitted.ends_with('…'));
                if let Some(prefix) = fitted.strip_suffix('…') {
                    assert!(
                        text.grapheme_indices(true)
                            .any(|(index, _)| index == prefix.len())
                    );
                }
            }
        }
        assert_eq!(fit_text(&ctx, "Camera", 100.0, 12.0), "Camera");
    }
}
