//! Tree 行内形状与图标呈现。
use super::*;
impl Tree {
    pub(super) fn render_rect(ctx: &mut UIRenderContext, rect: Rect, style: StyleProps) {
        let mut surface = StyledSurface::from_rect(rect).style(style.size(rect.width, rect.height));
        Component::render(&mut surface, ctx);
    }

    pub(super) fn render_line(ctx: &mut UIRenderContext, rect: Rect, style: StyleProps) {
        let width = style.border.width.unwrap_or(0.0).max(1.0);
        let line_style = StyleProps::new()
            .background(style.background.unwrap_or([0.0, 0.0, 0.0, 0.12]))
            .merge(style)
            .border_width(0.0);
        let rect = Rect::new(
            rect.x,
            rect.y,
            rect.width.max(width),
            rect.height.max(width),
        );
        Self::render_rect(ctx, rect, line_style);
    }

    pub(super) fn render_switcher(
        &self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        row: &VisibleNode,
    ) {
        if !row.has_children {
            return;
        }

        let center_y = y + self.config.row_height / 2.0;
        let expanded = self.expanded_keys.contains(&row.key);
        let icon = if expanded {
            SemanticIcon::Expand
        } else {
            SemanticIcon::Collapse
        };
        let style = StyleProps::new()
            .size(14.0, 14.0)
            .color(ctx.theme.colors.text_secondary)
            .merge(self.config.switcher_style);
        let mut switcher = StyledIcon::new(icon, 14.0)
            .position(x - 7.0, center_y - 7.0)
            .style(style);
        Component::render(&mut switcher, ctx);
    }

    pub(super) fn render_checkbox(
        &self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        checked: bool,
        indeterminate: bool,
    ) {
        let rect = Rect::new(x, y + 6.0, 16.0, 16.0);
        let border = if checked || indeterminate {
            ctx.theme.colors.primary
        } else {
            ctx.theme.colors.border
        };
        let bg = if checked || indeterminate {
            ctx.theme.colors.primary
        } else {
            ctx.theme.colors.bg_container
        };

        let checkbox_style = StyleProps::new()
            .size(rect.width, rect.height)
            .background(bg)
            .border_color(border)
            .border_width(1.0)
            .border_radius(3.0)
            .merge(self.config.checkbox_style)
            .merge(if checked || indeterminate {
                self.config.checkbox_checked_style
            } else {
                StyleProps::new()
            })
            .size(rect.width, rect.height);
        Self::render_rect(ctx, rect, checkbox_style);

        if checked {
            let mark_style = StyleProps::new()
                .size(10.0, 10.0)
                .color([1.0, 1.0, 1.0, 1.0])
                .merge(self.config.checkbox_mark_style);
            let mut mark = StyledIcon::new(SemanticIcon::Confirm, 10.0)
                .position(x + 3.0, y + 9.0)
                .style(mark_style);
            Component::render(&mut mark, ctx);
        } else if indeterminate {
            let mark_style = StyleProps::new()
                .background([1.0, 1.0, 1.0, 1.0])
                .merge(self.config.checkbox_mark_style)
                .size(8.0, 2.0);
            Self::render_rect(ctx, Rect::new(x + 4.0, y + 13.0, 8.0, 2.0), mark_style);
        }
    }

    pub(super) fn render_line_guides(
        &self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        row: &VisibleNode,
    ) {
        if !self.config.show_line || row.depth == 0 {
            return;
        }

        let line_color = [0.0, 0.0, 0.0, 0.12];
        let line_style = StyleProps::new()
            .background(line_color)
            .border_width(1.0)
            .merge(self.config.line_style);
        let center_y = y + self.config.row_height / 2.0;
        for depth in 0..row.depth {
            let guide_x = 12.0 + depth as f32 * self.config.indent;
            Self::render_line(
                ctx,
                Rect::new(guide_x, y, 1.0, self.config.row_height),
                line_style,
            );
        }
        Self::render_line(ctx, Rect::new(x - 10.0, center_y, 8.0, 1.0), line_style);
    }
}
