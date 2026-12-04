//! 字素适配、硬换行和局部测量工作量；不是Rust/GPU已执行证据。
use super::*;

#[test]
fn wrapped_text_preserves_complete_graphemes_and_spaces() {
    let ctx = crate::UIRenderContext::new_headless(400, 300, crate::Theme::light());
    let text = "工程 e\u{301} 👩‍🔬 路径 / 全部 空格";
    let out = wrap_text_by(text, 65., 32, 16384, |s| ctx.measure_text(s, 13.));
    assert!(!out.truncated);
    assert!(out.lines.len() > 1);
    assert_eq!(out.lines.concat(), text);
    let boundaries: Vec<_> = text
        .grapheme_indices(true)
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect();
    let mut consumed = 0;
    for line in &out.lines {
        assert!(ctx.measure_text(line, 13.) <= 65.);
        consumed += line.len();
        assert!(boundaries.contains(&consumed));
    }
}

#[test]
fn wrapped_text_preserves_lf_crlf_and_empty_lines() {
    let out = wrap_text_by("a\n\nb\r\nc\n", 20., 8, 16384, |s| {
        s.graphemes(true).count() as f32
    });
    assert_eq!(out.lines, ["a", "", "b", "c", ""]);
    assert!(!out.truncated);
}

#[test]
fn wrapped_text_marks_line_limit_and_unfit_whole_cluster() {
    let measure = |s: &str| {
        s.graphemes(true)
            .map(|g| if g == "👩‍🔬" { 4. } else { 1. })
            .sum()
    };
    let out = wrap_text_by("abcdefgh", 3., 2, 16384, measure);
    assert_eq!(out.lines, ["abc", "de…"]);
    assert!(out.truncated);
    let out = wrap_text_by("👩‍🔬later", 2., 8, 16384, measure);
    assert_eq!(out.lines, ["…"]);
    assert!(out.truncated);
    let out = wrap_text_by("abc", 0.5, 8, 16384, measure);
    assert!(out.lines.is_empty() && out.truncated);
}

#[test]
fn wrapped_text_source_limit_never_slices_combining_cluster() {
    let measure = |s: &str| s.graphemes(true).count() as f32;
    let out = wrap_text_by("e\u{301}ABC", 8., 4, 1, measure);
    assert_eq!(out.lines, ["…"]);
    let out = wrap_text_by("e\u{301}ABC", 8., 4, 3, measure);
    assert_eq!(out.lines, ["e\u{301}…"]);
    assert!(out.truncated);
}

#[test]
fn wrapped_text_probes_local_windows_instead_of_whole_remainder_per_row() {
    let text = "a".repeat(10000);
    let (mut calls, mut total, mut longest) = (0, 0, 0);
    let out = wrap_text_by(&text, 40., 8, 16384, |s| {
        calls += 1;
        total += s.len();
        longest = longest.max(s.len());
        s.graphemes(true).count() as f32
    });
    assert_eq!(out.lines.len(), 8);
    assert!(out.truncated && out.lines.last().unwrap().ends_with('…'));
    assert!(
        calls < 200 && longest <= 127 && total < 40000,
        "有限模型约束局部候选测量：calls={calls}, longest={longest}, total={total}"
    );
}
