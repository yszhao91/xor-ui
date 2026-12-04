//! 原字体整形、缓存与字形栅格回归合同。
use super::*;

#[test]
fn combining_sequence_uses_one_grapheme_index() {
    let fonts = FontSystem::new().expect("system font database");
    let shaped = fonts.shape_text("e\u{301}", 16.0);

    assert!(!shaped.glyphs.is_empty());
    assert!(shaped.glyphs.iter().all(|glyph| glyph.grapheme_index == 0));
}

#[test]
fn mixed_direction_text_preserves_bidi_levels_and_source_ranges() {
    let fonts = FontSystem::new().expect("system font database");
    let text = "abc אבג";
    let shaped = fonts.shape_text(text, 16.0);

    assert!(shaped.has_rtl);
    assert!(shaped.glyphs.iter().any(|glyph| glyph.rtl));
    assert!(shaped.glyphs.iter().any(|glyph| !glyph.rtl));
    assert!(shaped.glyphs.iter().all(|glyph| {
        glyph.source_range.start <= glyph.source_range.end && glyph.source_range.end <= text.len()
    }));
}

#[test]
fn rtl_run_uses_visual_glyph_order_without_losing_logical_clusters() {
    let fonts = FontSystem::new().expect("system font database");
    let shaped = fonts.shape_text("مرحبا", 18.0);
    let cluster_starts: Vec<usize> = shaped
        .glyphs
        .iter()
        .map(|glyph| glyph.source_range.start)
        .collect();

    assert!(!cluster_starts.is_empty());
    assert!(shaped.glyphs.iter().all(|glyph| glyph.rtl));
    assert!(cluster_starts.windows(2).all(|pair| pair[1] >= pair[0]));
    assert!(
        shaped.glyphs.windows(2).any(|pair| pair[1].x < pair[0].x),
        "RTL logical clusters should receive right-to-left visual positions"
    );
}

#[test]
fn multiline_layout_reports_lines_and_total_height() {
    let fonts = FontSystem::new().expect("system font database");
    let shaped = fonts.shape_text("Game UI\nواجهة اللعبة", 16.0);

    assert!(shaped.glyphs.iter().any(|glyph| glyph.line_index == 0));
    assert!(shaped.glyphs.iter().any(|glyph| glyph.line_index == 1));
    assert!(shaped.height >= shaped.line_height * 2.0);
}

#[test]
fn shaping_cache_returns_identical_layout() {
    let fonts = FontSystem::new().expect("system font database");
    let first = fonts.shape_text("Xor UI 编辑器", 15.0);
    let second = fonts.shape_text("Xor UI 编辑器", 15.0);

    assert_eq!(first, second);
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(fonts.state.borrow().shape_cache_len, 1);
}

#[test]
fn dpi_scaled_shaping_preserves_logical_metrics_and_uses_distinct_rasters() {
    let fonts = FontSystem::new().expect("system font database");
    let logical = fonts.shape_text_at_scale("Xor UI 编辑器", 15.0, 1.0);
    let high_dpi = fonts.shape_text_at_scale("Xor UI 编辑器", 15.0, 1.5);

    assert_eq!(logical.width, high_dpi.width);
    assert_eq!(logical.height, high_dpi.height);
    assert_eq!(high_dpi.glyphs[0].raster_scale, 1.5);
    assert_ne!(logical.glyphs[0].cache_key, high_dpi.glyphs[0].cache_key);
    assert_eq!(fonts.state.borrow().shape_cache_len, 2);
}

#[test]
fn shaped_glyph_rasterization_uses_the_same_font_result() {
    let fonts = FontSystem::new().expect("system font database");
    let shaped = fonts.shape_text("A", 18.0);
    let glyph = shaped.glyphs.first().expect("shaped glyph");
    let raster = fonts.rasterize(glyph).expect("glyph raster");

    assert_eq!(
        raster.pixels.len(),
        (raster.width * raster.height * 4) as usize
    );
}

#[test]
fn color_emoji_uses_color_glyph_rasterization_when_available() {
    let fonts = FontSystem::new().expect("system font database");
    let shaped = fonts.shape_text("🎮", 24.0);
    let glyph = shaped.glyphs.first().expect("emoji glyph");
    let raster = fonts.rasterize(glyph).expect("emoji raster");

    assert!(
        raster.is_color,
        "platform emoji font should provide color data"
    );
}
