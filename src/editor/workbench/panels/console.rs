//! 控制台面板。

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, current_theme, t};
use xor_ui::{Input, InputVariant, StyleProps};

use super::super::state::EditorWorkbenchState;
use super::super::{EditorConsoleEntryKind, EditorConsoleLevel};
use super::{
    console_input_rect, draw_label, draw_panel_block, draw_rule, editor_chip, editor_colors,
    inset_rect,
};

const HEADER_HEIGHT: f32 = 28.0;
const LOG_TOP_GAP: f32 = 8.0;
const LOG_ROW_HEIGHT: f32 = 22.0;

#[derive(Debug, Clone)]
struct ConsoleRow {
    source: String,
    message: String,
    level: EditorConsoleLevel,
    kind: EditorConsoleEntryKind,
}

#[cfg(test)]
pub(super) fn console_input_for_state(rect: Rect, state: &EditorWorkbenchState) -> Input {
    let colors = editor_colors(&current_theme());
    let input = console_input_rect(rect);
    let mut input = state
        .console_input
        .clone()
        .size(input.width, input.height)
        .position(input.x, input.y);
    input.config.placeholder = t("editor.type_command");
    input.config.prefix = Some("xor>".to_string());
    input.config.variant = InputVariant::Outlined;
    input.config.style = Some(
        StyleProps::new()
            .width(input.size.0)
            .height(input.size.1)
            .border_radius(6.0)
            .font_size(11.0)
            .background(colors.muted_surface)
            .border_color([0.0, 0.0, 0.0, 0.0])
            .border_width(0.0)
            .placeholder_color(colors.subtle_text)
            .affix_color(colors.accent),
    );
    input.update_transform(&Transform2D::identity());
    input
}

pub(super) fn configure_console_input(input: &mut Input, rect: Rect) {
    let colors = editor_colors(&current_theme());
    let bounds = console_input_rect(rect);
    input.size = (bounds.width, bounds.height);
    input.transform_mut().set_position(bounds.x, bounds.y);
    input.config.placeholder = t("editor.type_command");
    input.config.prefix = Some("xor>".to_string());
    input.config.variant = InputVariant::Outlined;
    input.config.style = Some(
        StyleProps::new()
            .width(bounds.width)
            .height(bounds.height)
            .border_radius(6.0)
            .font_size(11.0)
            .background(colors.muted_surface)
            .border_color(colors.border)
            .border_width(1.0)
            .placeholder_color(colors.subtle_text)
            .affix_color(colors.accent),
    );
    input.update_transform(&Transform2D::identity());
}

pub(in crate::editor::workbench) fn console_history_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    if inner.width < 132.0 {
        return Rect::new(-1.0, -1.0, 0.0, 0.0);
    }
    let width = 62.0_f32.min(inner.width * 0.30);
    let clear = console_clear_rect(rect);
    Rect::new(clear.x - 4.0 - width, inner.y + 3.0, width, 22.0)
}

pub(in crate::editor::workbench) fn console_clear_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    let width = 60.0_f32.min(inner.width * 0.30);
    Rect::new(inner.right() - width, inner.y + 3.0, width, 22.0)
}

pub(in crate::editor::workbench) fn row_viewport(rect: Rect) -> super::row_scroll::RowViewport {
    let inner = inset_rect(rect, 4.0);
    let top = inner.y + HEADER_HEIGHT + LOG_TOP_GAP;
    super::row_scroll::RowViewport {
        bounds: Rect::new(
            inner.x,
            top,
            inner.width,
            (console_input_rect(rect).y - 4.0 - top).max(0.0),
        ),
        row_height: LOG_ROW_HEIGHT,
    }
}

pub(in crate::editor::workbench) fn console_row_capacity(rect: Rect) -> usize {
    row_viewport(rect).capacity()
}

fn visible_rows(rect: Rect, state: &EditorWorkbenchState) -> Vec<ConsoleRow> {
    let mut rows = Vec::new();
    for entry in state.console.entries() {
        let lines = entry.message.lines().collect::<Vec<_>>();
        if lines.is_empty() {
            rows.push(ConsoleRow {
                source: entry.source.clone(),
                message: String::new(),
                level: entry.level,
                kind: entry.kind,
            });
            continue;
        }
        for (index, line) in lines.into_iter().enumerate() {
            rows.push(ConsoleRow {
                source: if index == 0 {
                    entry.source.clone()
                } else {
                    String::new()
                },
                message: line.to_string(),
                level: entry.level,
                kind: entry.kind,
            });
        }
    }
    let end = rows.len().saturating_sub(state.console.scroll_rows());
    let start = end.saturating_sub(console_row_capacity(rect));
    rows[start..end].to_vec()
}

pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    ctx.push_clip(rect);
    let colors = editor_colors(&ctx.theme);
    let inner = inset_rect(rect, 4.0);
    let filters = Rect::new(inner.x, inner.y, inner.width, HEADER_HEIGHT);
    draw_panel_block(ctx, filters, 5.0, colors.muted_surface);
    draw_label(
        ctx,
        &xor_ui::core::text_fit::fit_text(
            ctx,
            &format!(
                "Xor Console · {} {}",
                state.console.history().len(),
                t("editor.console_history_count")
            ),
            console_title_width(rect),
            11.0,
        ),
        filters.x + 8.0,
        filters.y + filters.height / 2.0,
        11.0,
        colors.muted_text,
    );
    let history_rect = console_history_rect(rect);
    if history_rect.width > 0.0 {
        let mut history = editor_chip(t("editor.console_history"), history_rect, false);
        Component::render(&mut history, ctx);
    }
    let mut clear = editor_chip(t("editor.console_clear"), console_clear_rect(rect), false);
    Component::render(&mut clear, ctx);

    let view = row_viewport(rect);
    let total = state.console.visible_line_count();
    state
        .console
        .set_scroll_rows(state.console.scroll_rows(), view.capacity());
    let body = view.text_bounds(total);
    ctx.push_clip(body);
    let mut y = body.y;
    let rows = visible_rows(rect, state);
    if rows.is_empty() {
        draw_label(
            ctx,
            &xor_ui::core::text_fit::fit_text(
                ctx,
                &t("editor.console_empty"),
                inner.width - 16.0,
                11.0,
            ),
            inner.x + 8.0,
            y + 12.0,
            11.0,
            colors.subtle_text,
        );
    }
    for row in rows {
        let color = match row.level {
            EditorConsoleLevel::Info if row.kind == EditorConsoleEntryKind::Command => {
                colors.accent
            }
            EditorConsoleLevel::Info => colors.muted_text,
            EditorConsoleLevel::Warning => colors.warning,
            EditorConsoleLevel::Error => ctx.theme.colors.error,
        };
        draw_label(
            ctx,
            &xor_ui::core::text_fit::fit_text(
                ctx,
                &row.source,
                66.0_f32.min(inner.width * 0.3),
                10.0,
            ),
            inner.x,
            y + 10.0,
            10.0,
            colors.subtle_text,
        );
        let offset = 74.0_f32.min(inner.width * 0.35);
        let message =
            xor_ui::core::text_fit::fit_text(ctx, &row.message, body.width - offset - 4.0, 11.0);
        draw_label(ctx, &message, inner.x + offset, y + 10.0, 11.0, color);
        draw_rule(ctx, inner.x, y + 18.0, body.width);
        y += LOG_ROW_HEIGHT;
    }

    ctx.pop_clip();
    view.paint(ctx, total, state.console.scroll_rows());
    configure_console_input(&mut state.console_input, rect);
    Component::render(&mut state.console_input, ctx);
    ctx.pop_clip();
}

fn console_title_width(rect: Rect) -> f32 {
    let history = console_history_rect(rect);
    let first = if history.width > 0.0 {
        history
    } else {
        console_clear_rect(rect)
    };
    (first.x - inset_rect(rect, 4.0).x - 16.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_console_header_keeps_title_and_actions_in_separate_regions() {
        for width in [80.0, 132.0, 180.0, 220.0, 400.0] {
            let panel = Rect::new(10.0, 20.0, width, 200.0);
            let inner = inset_rect(panel, 4.0);
            let history = console_history_rect(panel);
            let clear = console_clear_rect(panel);
            let title_end = inner.x + 8.0 + console_title_width(panel);
            assert!(title_end <= clear.x);
            if history.width > 0.0 {
                assert!(title_end <= history.x);
                assert!(history.right() < clear.x);
            }
            assert!(clear.x >= inner.x && clear.right() <= inner.right());
        }
    }
}
