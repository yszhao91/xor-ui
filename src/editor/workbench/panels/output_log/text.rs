//! 日志正文的命中和选区绘制使用与文字相同的字体、字号与 DPI。
use super::*;
use crate::core::{FontSystem, Point};
use crate::editor::workbench::state::output_log::{LogCursor, LogRow, LogSelection};

fn carets(text: &str, size: f32, scale: f32) -> Vec<(usize, f32)> {
    FontSystem::shared()
        .map(|font| {
            font.shape_text_at_scale(text, size, scale)
                .selection_carets(text)
        })
        .unwrap_or_else(|_| vec![(0, 0.0), (text.len(), 0.0)])
}

pub(in crate::editor::workbench) fn hit(
    state: &EditorWorkbenchState,
    rect: Rect,
    point: Point,
) -> Option<LogCursor> {
    let query = state.output_log_search.value();
    let total = state.output_log.visible_line_count(query);
    let view = row_viewport(rect);
    let end = total.saturating_sub(state.output_log.scroll_rows());
    let start = end.saturating_sub(view.capacity());
    if start >= end {
        return None;
    }
    let index = start
        + (((point.y - view.bounds.y) / ROW_HEIGHT).floor().max(0.0) as usize).min(end - start - 1);
    let row = state.output_log.rows(query).nth(index)?;
    let (text, size, x, offset) = if !row.source.is_empty() && point.x < view.bounds.x + 74.0 {
        (row.source, 10.0, view.bounds.x, 0)
    } else {
        (
            row.message,
            11.0,
            view.bounds.x + 74.0,
            if row.source.is_empty() {
                0
            } else {
                row.source.len() + 1
            },
        )
    };
    let byte = carets(text, size, state.output_log.scale_factor)
        .into_iter()
        .min_by(|a, b| {
            (a.1 - (point.x - x))
                .abs()
                .total_cmp(&(b.1 - (point.x - x)).abs())
        })?
        .0;
    Some(LogCursor {
        row: index,
        byte: offset + byte,
    })
}

pub(super) fn highlight(
    ctx: &mut UIRenderContext,
    row: LogRow<'_>,
    index: usize,
    origin: Point,
    selection: &LogSelection,
) {
    let (start, end) = selection.range();
    if start == end || index < start.row || index > end.row {
        return;
    }
    let a = if start.row == index { start.byte } else { 0 };
    let b = if end.row == index {
        end.byte
    } else {
        row.len()
    };
    let offset = if row.source.is_empty() {
        0
    } else {
        row.source.len() + 1
    };
    for (text, size, x, offset) in [
        (row.source, 10.0, origin.x, 0),
        (row.message, 11.0, origin.x + 74.0, offset),
    ] {
        if x == origin.x {
            ctx.push_clip(Rect::new(x, origin.y, 70.0, 18.0));
        }
        let stops = carets(text, size, ctx.scale_factor);
        let mut positions: std::collections::HashMap<usize, Vec<f32>> =
            std::collections::HashMap::new();
        for (byte, x) in stops {
            positions.entry(byte).or_default().push(x);
        }
        // 同一字节在双向文本的边界可以对应两个视觉位置；逐簇绘制避免跨空白连线。
        if let Ok(font) = FontSystem::shared() {
            let shaped = font.shape_text_at_scale(text, size, ctx.scale_factor);
            for glyph in &shaped.glyphs {
                let lo = glyph.source_range.start.max(a.saturating_sub(offset));
                let hi = glyph.source_range.end.min(b.saturating_sub(offset));
                if lo >= hi {
                    continue;
                }
                let x_at = |byte| {
                    positions.get(&byte).and_then(|xs| {
                        xs.iter().copied().find(|px| {
                            *px >= glyph.x - 0.01 && *px <= glyph.x + glyph.metrics.advance + 0.01
                        })
                    })
                };
                let left = x_at(lo).unwrap_or(glyph.x);
                let right = x_at(hi).unwrap_or(glyph.x + glyph.metrics.advance);
                let mut color = ctx.theme.colors.primary;
                color[3] = 0.3;
                let rect = Rect::new(x + left.min(right), origin.y, (right - left).abs(), 18.0);
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, color);
            }
        }
        if x == origin.x {
            ctx.pop_clip();
        }
    }
}
