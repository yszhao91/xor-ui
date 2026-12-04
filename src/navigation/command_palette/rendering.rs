//! 命令面板每段文本拥有独立测量预算和裁剪区域，不覆盖相邻列。
use super::*;

impl CommandPalette {
    pub(super) fn render_panel(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let panel = self.panel_rect();
        ctx.push_clip(panel);
        ctx.fill_rounded_rect(
            panel,
            panel.width,
            panel.height,
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(panel, 8.0, 1.0, theme.colors.border, None);
        let query_color = if self.query.is_empty() {
            theme.colors.text_secondary
        } else {
            theme.colors.text_primary
        };
        let query = if self.query.is_empty() {
            self.config.placeholder.as_str()
        } else {
            self.query.as_str()
        };
        let _ = ctx.draw_semantic_icon(
            SemanticIcon::Search,
            Point::new(14.0, 15.0),
            14.0,
            theme.colors.text_secondary,
        );
        paint_text(
            ctx,
            query,
            Rect::new(38.0, 0.0, (panel.width - 50.0).max(0.0), SEARCH_HEIGHT),
            14.0,
            query_color,
            TextAlign::Left,
        );
        let separator = Rect::new(0.0, SEARCH_HEIGHT - 1.0, panel.width, 1.0);
        ctx.fill_rounded_rect(
            separator,
            separator.width,
            separator.height,
            0.0,
            theme.colors.border,
        );
        let indices = self.matching_indices();
        if indices.is_empty() {
            paint_text(
                ctx,
                "没有匹配命令",
                Rect::new(
                    12.0,
                    SEARCH_HEIGHT,
                    (panel.width - 24.0).max(0.0),
                    self.config.row_height,
                ),
                13.0,
                theme.colors.text_secondary,
                TextAlign::Center,
            );
        }
        for (result, index) in indices.iter().copied().enumerate() {
            let item = &self.items[index];
            let row = Rect::new(
                6.0,
                SEARCH_HEIGHT + result as f32 * self.config.row_height,
                (panel.width - 12.0).max(0.0),
                self.config.row_height,
            );
            ctx.push_clip(row);
            if result == self.active_result {
                ctx.fill_rounded_rect(
                    row,
                    row.width,
                    row.height,
                    4.0,
                    theme.colors.component_hover,
                );
            }
            let color = if item.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            if let Some(icon) = item.icon {
                let _ = ctx.draw_semantic_icon(
                    icon,
                    Point::new(row.x + 10.0, row.y + row.height / 2.0 - 7.0),
                    14.0,
                    color,
                );
            }
            let (label, metadata) = row_text_regions(ctx, row, item);
            paint_text(ctx, &item.label, label, 13.0, color, TextAlign::Left);
            paint_text(
                ctx,
                item.shortcut.as_deref().unwrap_or(&item.group),
                metadata,
                12.0,
                theme.colors.text_secondary,
                TextAlign::Right,
            );
            ctx.pop_clip();
        }
        paint_text(
            ctx,
            "↑↓ 选择    Enter 执行    Esc 关闭",
            Rect::new(
                12.0,
                panel.height - FOOTER_HEIGHT,
                (panel.width - 24.0).max(0.0),
                FOOTER_HEIGHT,
            ),
            11.0,
            theme.colors.text_secondary,
            TextAlign::Left,
        );
        ctx.pop_clip();
    }
}

pub(super) fn row_text_regions(
    ctx: &UIRenderContext,
    row: Rect,
    item: &CommandPaletteItem,
) -> (Rect, Rect) {
    let start = row.x + 10.0 + if item.icon.is_some() { 24.0 } else { 0.0 };
    let end = (row.right() - 10.0).max(start);
    let available = end - start;
    let preferred_label = ctx.measure_text(&item.label, 13.0).min(available * 0.6);
    let metadata = item.shortcut.as_deref().unwrap_or(&item.group);
    let metadata_width = ctx
        .measure_text(metadata, 12.0)
        .min((available - preferred_label - 12.0).max(0.0));
    let label_end = if metadata_width > 0.0 {
        end - metadata_width - 12.0
    } else {
        end
    };
    (
        Rect::new(start, row.y, (label_end - start).max(0.0), row.height),
        Rect::new(end - metadata_width, row.y, metadata_width, row.height),
    )
}

fn paint_text(
    ctx: &mut UIRenderContext,
    text: &str,
    region: Rect,
    size: f32,
    color: [f32; 4],
    align: TextAlign,
) {
    if region.width <= 0.0 || region.height <= 0.0 {
        return;
    }
    let fitted = crate::core::text_fit::fit_text(ctx, text, region.width, size);
    let x = match align {
        TextAlign::Left => region.x,
        TextAlign::Center => region.x + region.width / 2.0,
        TextAlign::Right => region.right(),
    };
    ctx.push_clip(region);
    ctx.draw_text_overlay(
        &fitted,
        Point::new(x, region.y + region.height / 2.0),
        align,
        TextBaseline::Middle,
        color,
        size,
    );
    ctx.pop_clip();
}
