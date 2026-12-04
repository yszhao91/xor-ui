//! 输入正文、组合输入与编辑反馈共享一个裁剪区域。

use super::*;

impl Input {
    pub(in crate::data_entry::input) fn selection_feedback_color(
        &self,
        ctx: &UIRenderContext,
    ) -> [f32; 4] {
        let (color, alpha) = if self.focused {
            (ctx.theme.colors.primary, 0.42)
        } else {
            (ctx.theme.colors.text_secondary, 0.20)
        };
        [color[0], color[1], color[2], alpha]
    }

    /// 聚焦后占位文字退场；IME预编辑不是已提交value，但也不能和提示叠画。
    pub(in crate::data_entry::input) fn placeholder_is_visible(&self) -> bool {
        self.config.value.is_empty()
            && !self.focused
            && self.ime_state.preedit.as_deref().is_none_or(str::is_empty)
    }

    pub(super) fn render_text_body(
        &mut self,
        ctx: &mut UIRenderContext,
        viewport: Rect,
        text_x: f32,
        font_size: f32,
        style: ResolvedInputStyle,
    ) {
        let height = self.get_actual_height();
        let center = height / 2.0;
        let feedback_height = (font_size + 6.0).min((height - 4.0).max(1.0));
        let feedback_y = center - feedback_height / 2.0;
        let color = style
            .surface
            .text
            .color
            .unwrap_or(ctx.theme.colors.text_primary);
        let display = self.text_display();
        if display.preedit.is_none()
            && let Some((start, end)) = self.selection_range
        {
            let x = text_x + ctx.measure_text(&self.display_slice(0, start), font_size);
            let width = ctx.measure_text(&self.display_slice(start, end), font_size);
            let selection_color = self.selection_feedback_color(ctx);
            Self::render_feedback(
                ctx,
                Rect::new(x, feedback_y, width, feedback_height),
                viewport,
                StyleProps::new().background(selection_color),
            );
        }
        let (preedit_start, preedit_end) =
            display.preedit.unwrap_or((display.len(), display.len()));
        let masked = display.slice(0, preedit_start);
        let (text, text_color) = if self.placeholder_is_visible() {
            (&self.config.placeholder, style.placeholder_color)
        } else {
            (&masked, color)
        };
        Self::render_text(
            ctx,
            text,
            text_x,
            center,
            TextAlign::Left,
            TextBaseline::Middle,
            StyleProps::new().color(text_color).font_size(font_size),
        );
        if display.preedit.is_some() {
            let x = text_x + ctx.measure_text(&masked, font_size);
            let composing = display.slice(preedit_start, preedit_end);
            let preedit = &composing;
            let preedit_color = [color[0], color[1], color[2], 0.6];
            Self::render_text(
                ctx,
                preedit,
                x,
                center,
                TextAlign::Left,
                TextBaseline::Middle,
                StyleProps::new().color(preedit_color).font_size(font_size),
            );
            Self::render_feedback(
                ctx,
                Rect::new(
                    x,
                    feedback_y + feedback_height - 1.0,
                    ctx.measure_text(preedit, font_size),
                    1.0,
                ),
                viewport,
                StyleProps::new().background(preedit_color),
            );
            Self::render_text(
                ctx,
                display.slice(preedit_end, display.len()),
                x + ctx.measure_text(preedit, font_size),
                center,
                TextAlign::Left,
                TextBaseline::Middle,
                StyleProps::new().color(color).font_size(font_size),
            );
        }
        if self.focused && !self.config.disabled {
            let x = text_x + self.caret_advance(ctx, font_size);
            // 与文字收集一样使用当前累积世界位移，供平台候选窗口读取。
            let (dx, dy) = ctx.get_current_transform();
            self.cursor_world_rect = Rect::new(dx + x, dy + feedback_y, 1.0, feedback_height);
            if self.caret_is_visible() {
                Self::render_feedback(
                    ctx,
                    Rect::new(x, feedback_y, 1.0, feedback_height),
                    viewport,
                    style.cursor_style,
                );
            }
        }
    }

    pub(in crate::data_entry::input) fn render_feedback(
        ctx: &mut UIRenderContext,
        rect: Rect,
        viewport: Rect,
        style: StyleProps,
    ) {
        // 形状入口只粗剔除，因此选区/光标在生成几何前明确裁剪。
        let left = rect.x.max(viewport.x);
        let top = rect.y.max(viewport.y);
        let right = rect.right().min(viewport.right());
        let bottom = rect.bottom().min(viewport.bottom());
        if right <= left || bottom <= top {
            return;
        }
        let clipped = Rect::new(left, top, right - left, bottom - top);
        let mut surface =
            StyledSurface::from_rect(clipped).style(style.size(clipped.width, clipped.height));
        Component::render(&mut surface, ctx);
    }
}
