//! 输入正文和装饰的可见范围，使用测量值而非字符宽度估算。

use super::*;

impl Input {
    pub(in crate::data_entry::input) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let width = self
            .config
            .style
            .and_then(|style| style.width)
            .unwrap_or(self.size.0);
        let height = self.get_actual_height();
        let resolved = self.resolved_style(width, height);
        let font_size = resolved
            .surface
            .text
            .font_size
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        self.render_surface(ctx, width, height, resolved.surface);
        self.render_focus(ctx, width, height, &resolved);
        // 焦点外框可外伸，正文和装饰均受控件内部边界约束。
        ctx.push_clip(Rect::new(0.0, 0.0, width, height));
        let viewport = self.text_viewport(ctx, width, height, font_size);
        ctx.push_clip(viewport);
        if self.config.input_type == InputType::Textarea {
            self.render_textarea_body(ctx, viewport, font_size, resolved);
        } else {
            let origin = self.text_paint_origin(ctx, viewport, font_size);
            self.cache_text_metrics(ctx, origin, font_size);
            self.render_text_body(ctx, viewport, origin, font_size, resolved);
        }
        ctx.pop_clip();
        self.render_affixes(ctx, width, height, font_size, viewport, resolved);
        ctx.pop_clip();
    }

    pub(super) fn text_viewport(
        &self,
        ctx: &UIRenderContext,
        width: f32,
        height: f32,
        font_size: f32,
    ) -> Rect {
        self.text_viewport_with(width, height, font_size, |text| {
            ctx.measure_text(text, font_size)
        })
    }

    pub(in crate::data_entry::input) fn text_viewport_with(
        &self,
        width: f32,
        height: f32,
        font_size: f32,
        mut measure: impl FnMut(&str) -> f32,
    ) -> Rect {
        let (left_padding, right_padding) = self.text_padding_x();
        let mut left = left_padding;
        if self.config.prefix_icon.is_some() {
            left += font_size + 8.0;
        }
        if let Some(prefix) = &self.config.prefix {
            left += measure(prefix) + 8.0;
        }
        let mut right = width - right_padding;
        if self.config.show_count {
            right -= self.count_slot_width(font_size) + 8.0;
        }
        if let Some(clear) = self.clear_button_rect() {
            right = clear.x - 8.0;
        }
        if self.config.suffix_icon.is_some() {
            right -= font_size + 8.0;
        }
        if let Some(suffix) = &self.config.suffix {
            right -= measure(suffix) + 8.0;
        }
        left = left.min((width - right_padding).max(left_padding));
        Rect::new(left, 2.0, (right - left).max(0.0), (height - 4.0).max(0.0))
    }

    fn count_text(&self) -> String {
        self.config.max_length.map_or_else(
            || self.text_graphemes.len().to_string(),
            |max| format!("{}/{}", self.text_graphemes.len(), max),
        )
    }

    fn count_slot_width(&self, font_size: f32) -> f32 {
        // 保留原清除按钮命中合同；计数字样在此固定槽内裁剪，不覆盖正文。
        font_size * self.count_text().len() as f32 * 0.6
    }

    pub(super) fn caret_advance(&self, ctx: &UIRenderContext, font_size: f32) -> f32 {
        self.caret_advance_with(|text| ctx.measure_text(text, font_size))
    }

    fn text_paint_origin(&self, ctx: &UIRenderContext, viewport: Rect, font_size: f32) -> f32 {
        // 由现有光标数据推导滚动，不增加第二份文本或滚动状态。
        let scroll = if self.focused {
            (self.caret_advance(ctx, font_size) - (viewport.width - 1.0).max(0.0)).max(0.0)
        } else {
            0.0
        };
        viewport.x - scroll
    }

    fn render_affixes(
        &self,
        ctx: &mut UIRenderContext,
        width: f32,
        height: f32,
        font_size: f32,
        viewport: Rect,
        style: ResolvedInputStyle,
    ) {
        let (left_padding, right_padding) = self.text_padding_x();
        let center = height / 2.0;
        let affix = StyleProps::new()
            .color(style.affix_color)
            .font_size(font_size);
        // 两侧装饰有独立槽，长前缀不能进入正文。
        ctx.push_clip(Rect::new(
            left_padding,
            0.0,
            (viewport.x - left_padding).max(0.0),
            height,
        ));
        let mut left = left_padding;
        if let Some(icon) = self.config.prefix_icon {
            Self::render_icon(ctx, icon, left, center - font_size / 2.0, font_size, affix);
            left += font_size + 8.0;
        }
        if let Some(prefix) = &self.config.prefix {
            Self::render_text(
                ctx,
                prefix,
                left,
                center,
                TextAlign::Left,
                TextBaseline::Middle,
                affix,
            );
        }
        ctx.pop_clip();
        ctx.push_clip(Rect::new(
            viewport.right(),
            0.0,
            (width - right_padding - viewport.right()).max(0.0),
            height,
        ));
        let mut right = width - right_padding;
        if self.config.show_count {
            let slot = self.count_slot_width(font_size);
            right -= slot;
            ctx.push_clip(Rect::new(right, 0.0, slot, height));
            Self::render_text(
                ctx,
                self.count_text(),
                right,
                center,
                TextAlign::Left,
                TextBaseline::Middle,
                style.count_style,
            );
            ctx.pop_clip();
            right -= 8.0;
        }
        if let Some(rect) = self.clear_button_rect() {
            right = rect.x - 8.0;
            let mut button =
                StyledSurface::from_rect(rect).style(style.clear_button_style.size(16.0, 16.0));
            Component::render(&mut button, ctx);
            Self::render_icon(
                ctx,
                SemanticIcon::Close,
                rect.x + 3.0,
                rect.y + 3.0,
                10.0,
                style.clear_icon_style,
            );
        }
        if let Some(icon) = self.config.suffix_icon {
            right -= font_size;
            Self::render_icon(ctx, icon, right, center - font_size / 2.0, font_size, affix);
            right -= 8.0;
        }
        if let Some(suffix) = &self.config.suffix {
            right -= ctx.measure_text(suffix, font_size);
            Self::render_text(
                ctx,
                suffix,
                right,
                center,
                TextAlign::Left,
                TextBaseline::Middle,
                affix,
            );
        }
        ctx.pop_clip();
    }
}
