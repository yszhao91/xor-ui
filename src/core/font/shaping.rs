//! 原CosmicText整形及路径校验，真实样式进入同一字体管线。
use super::*;

pub(super) fn shape_text(
    system: &mut CosmicFontSystem,
    text: &str,
    size: f32,
    scale_factor: f32,
    style: FontTextStyle,
) -> ShapedText {
    let line_height = size * 1.5;
    let mut buffer = Buffer::new_empty(Metrics::new(size, line_height));
    buffer.set_wrap(system, Wrap::None);
    let mut attrs = Attrs::new();
    attrs = attrs.weight(cosmic_text::Weight(if style.bold {
        700
    } else {
        style.weight.clamp(1, 1000)
    }));
    if style.italic {
        attrs = attrs.style(cosmic_text::Style::Italic);
    }
    if style.monospace {
        attrs = attrs.family(cosmic_text::Family::Monospace);
    } else if style.serif {
        attrs = attrs.family(cosmic_text::Family::Serif);
    }
    buffer.set_text(system, text, &attrs, Shaping::Advanced, None);

    let line_starts = line_starts(text);
    let grapheme_starts: Vec<usize> = text
        .grapheme_indices(true)
        .map(|(start, _)| start)
        .collect();
    let mut glyphs = Vec::new();
    let mut width = 0.0f32;
    let mut height = 0.0f32;
    let mut has_rtl = false;

    for run in buffer.layout_runs() {
        let line_start = line_starts.get(run.line_i).copied().unwrap_or_default();
        width = width.max(run.line_w);
        height = height.max(run.line_top + run.line_height);
        has_rtl |= run.rtl;

        for glyph in run.glyphs {
            let source_start = (line_start + glyph.start).min(text.len());
            let source_end = (line_start + glyph.end).min(text.len());
            // CosmicText 的 offset 是物理像素；行基线随 DPI 同步放大，不能混用逻辑 Y。
            let physical = glyph.physical((0.0, run.line_y * scale_factor), scale_factor);
            let rtl = glyph.level.is_rtl();
            has_rtl |= rtl;
            glyphs.push(ShapedGlyph {
                glyph_id: glyph.glyph_id,
                source_range: source_start..source_end,
                grapheme_index: grapheme_index_at(&grapheme_starts, source_start),
                line_index: run.line_i,
                x: glyph.x,
                y: run.line_y,
                rtl,
                metrics: GlyphMetrics {
                    advance: glyph.w,
                    width: glyph.w,
                    height: run.line_height,
                    bearing_x: 0.0,
                    bearing_y: run.line_y - run.line_top,
                },
                cache_key: physical.cache_key,
                physical_x: physical.x,
                physical_y: physical.y,
                raster_scale: scale_factor,
            });
        }
    }

    ShapedText {
        glyphs,
        width,
        height: height.max(line_height),
        line_height,
        has_rtl,
    }
}

pub(super) fn normalize_font_size(font_size: f32) -> f32 {
    if font_size.is_finite() {
        font_size.max(1.0)
    } else {
        1.0
    }
}

pub(super) fn normalize_scale_factor(scale_factor: f32) -> f32 {
    if scale_factor.is_finite() {
        scale_factor.max(0.1)
    } else {
        1.0
    }
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(
        text.char_indices()
            .filter_map(|(index, character)| (character == '\n').then_some(index + 1)),
    );
    starts
}

fn grapheme_index_at(starts: &[usize], byte_index: usize) -> usize {
    starts
        .partition_point(|start| *start <= byte_index)
        .saturating_sub(1)
}

pub(super) fn validate_font_path(path: &Path) -> Result<(), FontError> {
    if is_font_file(path) && path.is_file() {
        Ok(())
    } else {
        Err(FontError::InvalidPath(path.to_path_buf()))
    }
}

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "ttf" | "otf" | "ttc" | "otc"
            )
        })
}

pub(super) fn font_paths(database: &fontdb::Database) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for face in database.faces() {
        let path = match &face.source {
            fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => Some(path),
            fontdb::Source::Binary(_) => None,
        };
        if let Some(path) = path
            && !paths.contains(path)
        {
            paths.push(path.clone());
        }
    }
    paths
}
