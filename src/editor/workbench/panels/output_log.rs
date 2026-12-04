//! 编辑器、引擎与运行时的持续 Output Log 面板。

use xor_ui::core::component::Component;
use xor_ui::core::{Rect, UIRenderContext, current_theme, t};
use xor_ui::{Input, InputVariant, StyleProps};

use super::super::EditorConsoleLevel;
use super::super::state::EditorWorkbenchState;
use super::{draw_label, draw_panel_block, draw_rule, editor_chip, editor_colors, inset_rect};

const HEADER_HEIGHT: f32 = 62.0;
const ROW_HEIGHT: f32 = 22.0;
pub(in crate::editor::workbench) mod text;

pub(in crate::editor::workbench) fn search_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(
        inner.x + 6.0,
        inner.y + 3.0,
        (inner.width - 150.0).max(80.0),
        26.0,
    )
}

pub(in crate::editor::workbench) fn follow_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(inner.right() - 136.0, inner.y + 5.0, 72.0, 22.0)
}

pub(in crate::editor::workbench) fn clear_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(inner.right() - 60.0, inner.y + 5.0, 60.0, 22.0)
}

pub(in crate::editor::workbench) fn filter_rects(rect: Rect) -> [(EditorConsoleLevel, Rect); 3] {
    let inner = inset_rect(rect, 4.0);
    [
        (
            EditorConsoleLevel::Info,
            Rect::new(inner.x + 6.0, inner.y + 34.0, 62.0, 22.0),
        ),
        (
            EditorConsoleLevel::Warning,
            Rect::new(inner.x + 72.0, inner.y + 34.0, 70.0, 22.0),
        ),
        (
            EditorConsoleLevel::Error,
            Rect::new(inner.x + 146.0, inner.y + 34.0, 62.0, 22.0),
        ),
    ]
}

pub(in crate::editor::workbench) fn row_viewport(rect: Rect) -> super::row_scroll::RowViewport {
    let inner = inset_rect(rect, 4.0);
    super::row_scroll::RowViewport {
        bounds: Rect::new(
            inner.x,
            inner.y + HEADER_HEIGHT,
            inner.width,
            (inner.height - HEADER_HEIGHT).max(0.0),
        ),
        row_height: ROW_HEIGHT,
    }
}

pub(in crate::editor::workbench) fn configure_search(input: &mut Input, rect: Rect) {
    let colors = editor_colors(&current_theme());
    let bounds = search_rect(rect);
    input.set_size(bounds.width, bounds.height);
    input.transform_mut().set_position(bounds.x, bounds.y);
    input.config.placeholder = t("editor.output_log_search");
    input.config.variant = InputVariant::Outlined;
    input.config.style = Some(
        StyleProps::new()
            .size(bounds.width, bounds.height)
            .border_radius(5.0)
            .font_size(10.0)
            .background(colors.surface)
            .border_color(colors.border)
            .border_width(1.0)
            .placeholder_color(colors.subtle_text),
    );
}

pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    ctx.push_clip(rect);
    let colors = editor_colors(&ctx.theme);
    let inner = inset_rect(rect, 4.0);
    let header = Rect::new(inner.x, inner.y, inner.width, HEADER_HEIGHT - 4.0);
    draw_panel_block(ctx, header, 5.0, colors.muted_surface);
    configure_search(&mut state.output_log_search, rect);
    Component::render(&mut state.output_log_search, ctx);

    let follow_label = if state.output_log.follow_tail() {
        t("editor.output_log_follow")
    } else {
        t("editor.output_log_paused")
    };
    let mut follow = editor_chip(
        follow_label,
        follow_rect(rect),
        state.output_log.follow_tail(),
    );
    Component::render(&mut follow, ctx);
    let mut clear = editor_chip(t("editor.console_clear"), clear_rect(rect), false);
    Component::render(&mut clear, ctx);
    for (level, bounds) in filter_rects(rect) {
        let count = state
            .output_log
            .entries()
            .iter()
            .filter(|entry| entry.level == level)
            .count();
        let label = match level {
            EditorConsoleLevel::Info => t("editor.info"),
            EditorConsoleLevel::Warning => t("editor.warning"),
            EditorConsoleLevel::Error => t("editor.error"),
        };
        let mut chip = editor_chip(
            format!("{label} {count}"),
            bounds,
            state.output_log.is_level_visible(level),
        );
        Component::render(&mut chip, ctx);
    }

    let view = row_viewport(rect);
    state.output_log.scale_factor = ctx.scale_factor;
    let total = state
        .output_log
        .visible_line_count(state.output_log_search.value());
    // 布局/筛选改变只夹取位置，保留用户暂停自动跟随的选择。
    state
        .output_log
        .clamp_scroll(view.capacity(), state.output_log_search.value());
    let body = view.text_bounds(total);
    ctx.push_clip(body);
    let mut y = body.y;
    let end = total.saturating_sub(state.output_log.scroll_rows());
    let start = end.saturating_sub(view.capacity());
    if start == end {
        draw_label(
            ctx,
            &t("editor.output_log_empty"),
            inner.x + 8.0,
            y + 12.0,
            11.0,
            colors.subtle_text,
        );
    }
    for (index, row) in state
        .output_log
        .rows(state.output_log_search.value())
        .enumerate()
        .skip(start)
        .take(end - start)
    {
        text::highlight(
            ctx,
            row,
            index,
            crate::Point::new(body.x, y),
            &state.output_log.selection,
        );
        let color = match row.level {
            EditorConsoleLevel::Info => colors.muted_text,
            EditorConsoleLevel::Warning => colors.warning,
            EditorConsoleLevel::Error => ctx.theme.colors.error,
        };
        ctx.push_clip(Rect::new(inner.x, y, 70.0, ROW_HEIGHT));
        draw_label(ctx, row.source, inner.x, y + 10.0, 10.0, colors.subtle_text);
        ctx.pop_clip();
        draw_label(ctx, row.message, inner.x + 74.0, y + 10.0, 11.0, color);
        draw_rule(ctx, inner.x, y + 18.0, body.width);
        y += ROW_HEIGHT;
    }
    ctx.pop_clip();
    view.paint(ctx, total, state.output_log.scroll_rows());
    ctx.pop_clip();
}
