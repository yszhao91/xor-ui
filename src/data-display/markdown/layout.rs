//! 所有排版使用原FontSystem的真实字体测量，派生块可跨消息revision复用。
use super::{model::*, wrap};
use crate::core::{Rect, UIRenderContext, font::FontTextStyle};
use std::{ops::Range, sync::Arc};

pub(super) fn build(
    ctx: &UIRenderContext,
    blocks: &[MarkdownBlock],
    source: Range<usize>,
    y: f32,
    width: f32,
    style: MarkdownStyle,
) -> (Arc<MarkdownChunk>, usize) {
    let mut chunk = MarkdownChunk {
        source,
        y,
        height: 0.0,
        runs: Vec::new(),
        surfaces: Vec::new(),
        copies: Vec::new(),
    };
    let mut cursor = y;
    let mut bytes = 0;
    for block in blocks {
        let first_run = chunk.runs.len();
        let indent = (block.quote as f32 * 14.0).min((width - 24.0).max(0.0));
        let mut content = block.spans.clone();
        if !block.prefix.is_empty() {
            content.insert(
                0,
                MarkdownSpan {
                    text: Arc::from(block.prefix.as_str()),
                    style: Default::default(),
                    inline_code: false,
                },
            );
        }
        let begin = cursor;
        match &block.kind {
            BlockKind::Heading(level) => {
                for span in &mut content {
                    span.style.bold = true;
                }
                let size = style.font_size * (1.9 - (*level as f32 - 1.0) * 0.13).max(1.05);
                let (runs, height, used) = wrap::wrap(
                    ctx,
                    &content,
                    Rect::new(indent, cursor, (width - indent).max(1.0), 0.0),
                    size,
                    size * 1.55,
                );
                chunk.runs.extend(runs);
                cursor += height;
                bytes += used;
            }
            BlockKind::Code(language) => {
                let header = 26.0;
                let (runs, height, used) = wrap::wrap(
                    ctx,
                    &content,
                    Rect::new(
                        indent + 10.0,
                        cursor + header,
                        (width - indent - 20.0).max(1.0),
                        0.0,
                    ),
                    style.code_font_size,
                    style.line_height,
                );
                chunk.runs.extend(runs);
                bytes += used;
                let bounds = Rect::new(
                    indent,
                    cursor,
                    (width - indent).max(1.0),
                    height + header + 8.0,
                );
                chunk.surfaces.push(MarkdownSurface {
                    bounds,
                    kind: SurfaceKind::Code,
                });
                let title = language.split_whitespace().next().unwrap_or_default();
                if !title.is_empty() {
                    chunk.runs.push(MarkdownRun {
                        text: Arc::from(title),
                        range: 0..title.len(),
                        bounds: Rect::new(
                            indent + 10.0,
                            cursor + 2.0,
                            (width - indent - 52.0).max(0.0),
                            22.0,
                        ),
                        size: 12.0,
                        style: FontTextStyle {
                            monospace: true,
                            ..Default::default()
                        },
                        inline_code: false,
                        carets: Vec::new(),
                        block_start: false,
                    });
                }
                if let Some(range) = &block.code_source {
                    chunk.copies.push(MarkdownCopyTarget {
                        bounds: Rect::new(
                            (width - 30.0).max(indent),
                            cursor + 3.0,
                            (width - indent).min(24.0),
                            20.0,
                        ),
                        source_range: range.clone(),
                    });
                }
                cursor += bounds.height;
            }
            BlockKind::Table => {
                let columns = block.cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
                let cell_width = (width - indent) / columns as f32;
                for (row_index, row) in block.cells.iter().enumerate() {
                    let mut height = style.line_height + 12.0;
                    let mut cells = Vec::new();
                    for (column, spans) in row.iter().enumerate() {
                        let mut spans = spans.clone();
                        if row_index == 0 {
                            for span in &mut spans {
                                span.style.bold = true;
                            }
                        }
                        let (runs, cell_height, used) = wrap::wrap(
                            ctx,
                            &spans,
                            Rect::new(
                                indent + column as f32 * cell_width + 6.0,
                                cursor + 6.0,
                                (cell_width - 12.0).max(1.0),
                                0.0,
                            ),
                            style.font_size,
                            style.line_height,
                        );
                        height = height.max(cell_height + 12.0);
                        bytes += used;
                        cells.extend(runs);
                    }
                    for column in 0..columns {
                        chunk.surfaces.push(MarkdownSurface {
                            bounds: Rect::new(
                                indent + column as f32 * cell_width,
                                cursor,
                                cell_width,
                                height,
                            ),
                            kind: if row_index == 0 {
                                SurfaceKind::TableHeader
                            } else {
                                SurfaceKind::TableCell
                            },
                        });
                    }
                    chunk.runs.extend(cells);
                    cursor += height;
                }
            }
            BlockKind::Rule => {
                chunk.surfaces.push(MarkdownSurface {
                    bounds: Rect::new(indent, cursor + 5.0, width - indent, 1.0),
                    kind: SurfaceKind::Rule,
                });
                cursor += 12.0;
            }
            BlockKind::Paragraph => {
                let (runs, height, used) = wrap::wrap(
                    ctx,
                    &content,
                    Rect::new(indent, cursor, (width - indent).max(1.0), 0.0),
                    style.font_size,
                    style.line_height,
                );
                chunk.runs.extend(runs);
                cursor += height;
                bytes += used;
            }
        }
        if block.quote > 0 {
            chunk.surfaces.push(MarkdownSurface {
                bounds: Rect::new((indent - 8.0).max(0.0), begin, 2.0, cursor - begin),
                kind: SurfaceKind::Quote,
            });
        }
        if let Some(run) = chunk.runs[first_run..]
            .iter_mut()
            .find(|run| !run.carets.is_empty())
        {
            run.block_start = !block.continuation;
        }
        cursor += style.block_gap;
    }
    chunk.height = (cursor - y).max(0.0);
    chunk
        .runs
        .sort_by(|left, right| left.bounds.y.total_cmp(&right.bounds.y));
    (Arc::new(chunk), bytes)
}
