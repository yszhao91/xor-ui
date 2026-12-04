//! 补全浮层在 Dock 内容绘制后输出，独立裁剪，避免被父面板盖住。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn draw_ai_composer_overlay(&self, ctx: &mut UIRenderContext) {
        let Some(panel) = self.ai_panel_rect() else {
            return;
        };
        self.with_state(|state| {
            refresh(state);
            if state.ai_composer.trigger.is_none()
                || state.ai_composer.dismissed == state.ai_composer.trigger
            {
                return;
            }
            let count = state.ai_composer.candidates.len();
            let input = input_rect(panel);
            let caret_world = state.ai_input.get_cursor_rect(ctx);
            let caret = self
                .transform
                .world_point_to_local(crate::core::Point::new(caret_world.x, caret_world.y))
                .unwrap_or(crate::core::Point::new(input.x, input.y));
            let width = input.width.min(440.0).min((self.size.0 - 16.0).max(1.0));
            let height =
                (28.0 + count.clamp(1, 6) as f32 * 44.0).min((self.size.1 - 16.0).max(1.0));
            let x = caret.x.clamp(8.0, (self.size.0 - width - 8.0).max(8.0));
            let y = if caret.y + caret_world.height + height + 8.0 <= self.size.1 {
                caret.y + caret_world.height + 4.0
            } else {
                (caret.y - height - 4.0).max(8.0)
            };
            let popup = Rect::new(x, y, width, height);
            state.ai_composer.popup = popup;
            state.ai_composer.row_capacity = ((height - 28.0) / 44.0).floor().max(1.0) as usize;
            let capacity = state.ai_composer.row_capacity;
            if state.ai_composer.selected < state.ai_composer.scroll_row {
                state.ai_composer.scroll_row = state.ai_composer.selected;
            }
            if state.ai_composer.selected >= state.ai_composer.scroll_row + capacity {
                state.ai_composer.scroll_row = state.ai_composer.selected + 1 - capacity;
            }
            let colors = editor_colors(&ctx.theme);
            draw_panel_block(ctx, popup, 7.0, colors.root);
            draw_panel_outline(ctx, popup, 7.0, 1.0, colors.border);
            ctx.push_clip(popup);
            draw_label(
                ctx,
                &t("editor.ai_completion_hint"),
                x + 8.0,
                y + 14.0,
                10.0,
                colors.subtle_text,
            );
            if count == 0 {
                draw_label(
                    ctx,
                    &t("editor.ai_completion_empty"),
                    x + 8.0,
                    y + 47.0,
                    11.0,
                    colors.muted_text,
                );
            }
            for (index, item) in state
                .ai_composer
                .candidates
                .iter()
                .enumerate()
                .skip(state.ai_composer.scroll_row)
                .take(capacity)
            {
                let row = Rect::new(
                    x + 3.0,
                    y + 28.0 + (index - state.ai_composer.scroll_row) as f32 * 44.0,
                    width - 6.0,
                    44.0,
                );
                if index == state.ai_composer.selected {
                    draw_panel_block(ctx, row, 4.0, colors.muted_surface);
                }
                draw_label(
                    ctx,
                    &format!("{} · {}", kind_label(item.kind), item.label),
                    row.x + 5.0,
                    row.y + 13.0,
                    11.0,
                    colors.text,
                );
                draw_label(
                    ctx,
                    &item.description,
                    row.x + 5.0,
                    row.y + 32.0,
                    9.0,
                    colors.subtle_text,
                );
            }
            if let Some(metrics) = geometry::scrollbar(&state.ai_composer) {
                draw_panel_block(ctx, metrics.track, 2.0, colors.muted_surface);
                draw_panel_block(ctx, metrics.thumb, 2.0, colors.border);
            }
            ctx.pop_clip();
        });
    }
}
fn kind_label(kind: EditorAiSuggestionKind) -> String {
    t(match kind {
        EditorAiSuggestionKind::Agent => "editor.ai_suggestion_agent",
        EditorAiSuggestionKind::Skill => "editor.ai_suggestion_skill",
        EditorAiSuggestionKind::Tool => "editor.ai_role_tool",
        EditorAiSuggestionKind::Entity => "editor.ai_suggestion_entity",
        EditorAiSuggestionKind::Asset => "editor.ai_suggestion_asset",
    })
}
