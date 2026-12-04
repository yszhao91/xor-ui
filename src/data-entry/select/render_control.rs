//! 原Select的render_control职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        self.set_popup_viewport(ctx.width as f32, ctx.height as f32);
        let theme = ctx.theme.clone();
        let height = self.control_height();
        let font_size = self.config.size.select_font_size();
        let padding_x = self.config.size.select_padding_x();
        let bounds = self.control_bounds();

        if self.config.disabled {
            self.state = SelectState::Disabled;
        }

        let bg_color = if self.borderless {
            if self.state == SelectState::Hover {
                theme.colors.component_hover
            } else {
                [0.; 4]
            }
        } else if self.config.disabled {
            theme.colors.bg_elevated
        } else {
            theme.colors.bg_container
        };
        let border_color = match self.state {
            SelectState::Focus => theme.colors.primary,
            SelectState::Hover => theme.colors.primary_hover,
            SelectState::Disabled => theme.colors.border,
            SelectState::Normal => theme.colors.border,
        };

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            theme.border_radius.sm,
            bg_color,
        );
        if !self.borderless || self.state == SelectState::Focus {
            ctx.stroke_rounded_rect(bounds, theme.border_radius.sm, 1.0, border_color, None);
        }

        if matches!(self.state, SelectState::Focus) && !self.config.disabled && !self.borderless {
            let focus_offset = 2.0;
            ctx.stroke_rounded_rect(
                Rect::new(
                    -focus_offset,
                    -focus_offset,
                    self.size.0 + focus_offset * 2.0,
                    height + focus_offset * 2.0,
                ),
                theme.border_radius.sm + focus_offset,
                2.0,
                theme.colors.primary_outline,
                None,
            );
        }

        let right_limit = if self.show_clear() {
            self.clear_rect().x - TAG_GAP
        } else {
            self.size.0 - padding_x - 24.0
        };

        if matches!(self.config.mode, SelectMode::Single) || self.selected_indices.is_empty() {
            let display_text = self.display_text();
            let is_placeholder = self.selected_indices.is_empty()
                && !(self.config.show_search && self.is_open && !self.search_text.is_empty());
            let text_color = if self.config.disabled {
                theme.colors.text_disabled
            } else if is_placeholder {
                theme.colors.text_tertiary
            } else {
                theme.colors.text_primary
            };

            let text_rect = Rect::new(padding_x, 0.0, (right_limit - padding_x).max(0.0), height);
            let display_text =
                crate::core::text_fit::fit_text(ctx, &display_text, text_rect.width, font_size);
            ctx.push_clip(text_rect);
            ctx.draw_text(
                &display_text,
                Point::new(padding_x, height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                font_size,
            );
            ctx.pop_clip();
        } else {
            self.render_tags(ctx, padding_x, right_limit, height, font_size);
        }

        if self.show_clear() {
            self.render_clear(ctx, self.clear_rect(), theme.colors.text_secondary);
        } else {
            let arrow_x = self.size.0 - padding_x - 12.0;
            self.render_arrow(ctx, arrow_x, height / 2.0, theme.colors.text_secondary);
        }

        if self.is_open && !self.config.disabled {
            ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
                ctx.with_popup_clip(|ctx| self.render_dropdown(ctx));
            });
        }
    }

    pub(super) fn render_arrow(&self, ctx: &mut UIRenderContext, x: f32, y: f32, color: [f32; 4]) {
        let icon = if self.is_open {
            SemanticIcon::ChevronUp
        } else {
            SemanticIcon::ChevronDown
        };
        ctx.draw_semantic_icon(
            icon,
            Point::new(x, y - CONTROL_ICON_SIZE / 2.0),
            CONTROL_ICON_SIZE,
            color,
        );
    }

    pub(super) fn render_clear(&self, ctx: &mut UIRenderContext, rect: Rect, color: [f32; 4]) {
        let center = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let radius = rect.width / 2.0;
        ctx.fill_rounded_rect(rect, rect.width, rect.height, radius, [0.0, 0.0, 0.0, 0.04]);
        ctx.draw_semantic_icon(
            SemanticIcon::Close,
            Point::new(center.0 - 5.0, center.1 - 5.0),
            10.0,
            color,
        );
    }

    pub(super) fn render_checkmark(
        &self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        color: [f32; 4],
    ) {
        ctx.draw_semantic_icon(
            SemanticIcon::Confirm,
            Point::new(x, y - CONTROL_ICON_SIZE / 2.0),
            CONTROL_ICON_SIZE,
            color,
        );
    }
}
