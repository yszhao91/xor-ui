//! 字体实际整形后的UTF-8簇换行，单次整形片段最多8KiB。
use super::model::*;
use crate::core::{Rect, UIRenderContext};
use std::{collections::BTreeMap, ops::Range};

pub(super) fn wrap(
    ctx: &UIRenderContext,
    spans: &[MarkdownSpan],
    area: Rect,
    size: f32,
    line: f32,
) -> (Vec<MarkdownRun>, f32, usize) {
    let Some(fonts) = ctx.text_renderer.font_system.as_ref() else {
        return (Vec::new(), line, 0);
    };
    let (mut x, mut y) = (area.x, area.y);
    let mut runs = Vec::new();
    let mut shaped_bytes = 0;
    for span in spans {
        let mut offset = 0;
        for logical in span.text.split_inclusive('\n') {
            let content = logical.strip_suffix('\n').unwrap_or(logical);
            let mut start = 0;
            while start < content.len() {
                let end = boundary(content, start, 8192);
                let part = &content[start..end];
                let shaped = fonts.shape_styled_at_scale(part, size, ctx.scale_factor, span.style);
                shaped_bytes += part.len();
                let mut clusters: BTreeMap<usize, (usize, f32)> = BTreeMap::new();
                for glyph in &shaped.glyphs {
                    clusters
                        .entry(glyph.source_range.start)
                        .and_modify(|cluster| {
                            cluster.0 = cluster.0.max(glyph.source_range.end);
                            cluster.1 += glyph.metrics.advance;
                        })
                        .or_insert((glyph.source_range.end, glyph.metrics.advance));
                }
                let (mut piece_start, mut piece_end, mut advance) = (0, 0, 0.0);
                for (&cluster_start, &(cluster_end, width)) in &clusters {
                    if x + advance + width > area.right() && x + advance > area.x {
                        push(
                            &mut runs,
                            span,
                            offset + start + piece_start..offset + start + piece_end,
                            Rect::new(x, y, advance.min((area.right() - x).max(0.0)), line),
                            size,
                            &clusters,
                            offset + start,
                        );
                        x = area.x;
                        y += line;
                        piece_start = cluster_start;
                        advance = 0.0;
                    }
                    piece_end = cluster_end;
                    advance += width;
                }
                push(
                    &mut runs,
                    span,
                    offset + start + piece_start..offset + start + piece_end,
                    Rect::new(x, y, advance.min((area.right() - x).max(0.0)), line),
                    size,
                    &clusters,
                    offset + start,
                );
                x += advance;
                start = end;
            }
            if logical.ends_with('\n') {
                x = area.x;
                y += line;
            }
            offset += logical.len();
        }
    }
    (runs, (y - area.y + line).max(line), shaped_bytes)
}

fn push(
    output: &mut Vec<MarkdownRun>,
    span: &MarkdownSpan,
    range: Range<usize>,
    bounds: Rect,
    size: f32,
    clusters: &BTreeMap<usize, (usize, f32)>,
    base: usize,
) {
    if range.start < range.end {
        let mut carets = vec![(0, 0.0)];
        let mut advance = 0.0;
        for (&start, &(end, width)) in clusters.range(range.start - base..range.end - base) {
            let _ = start;
            advance += width;
            carets.push((end + base - range.start, advance));
        }
        output.push(MarkdownRun {
            text: span.text.clone(),
            range,
            bounds,
            size,
            style: span.style,
            inline_code: span.inline_code,
            carets,
            block_start: false,
        });
    }
}

pub(super) fn boundary(text: &str, start: usize, maximum: usize) -> usize {
    let mut end = (start + maximum).min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    end
}
