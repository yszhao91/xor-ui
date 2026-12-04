//! 选区不能切断组合音标或 emoji；双向与 DPI 沿真实整形结果。
use crate::core::FontSystem;
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn caret_stops_are_grapheme_boundaries_at_all_dpi_scales() {
    let font = FontSystem::shared().unwrap();
    for text in ["A你e\u{301}👩‍💻B", "שלום", "AمرحباB", "office"] {
        let boundaries: Vec<_> = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain([text.len()])
            .collect();
        for scale in [1., 1.25, 1.5, 2.] {
            let shaped = font.shape_text_at_scale(text, 11., scale);
            let carets = shaped.selection_carets(text);
            for (byte, x) in &carets {
                assert!(boundaries.contains(byte));
                assert!(x.is_finite() && *x >= -0.01 && *x <= shaped.width + 0.01);
            }
            assert!(carets.iter().any(|(byte, _)| *byte == 0));
            assert!(carets.iter().any(|(byte, _)| *byte == text.len()));
        }
    }
}
