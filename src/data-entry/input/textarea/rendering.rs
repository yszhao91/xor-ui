//! 多行可见绘制、逐行选区和二维光标，使用原 Input 裁剪与原滚动条几何。
use super::*;
use crate::layout::scrollbar::VerticalScrollMetrics;
impl Input {
    pub(in crate::data_entry::input) fn render_textarea_body(
        &mut self,
        ctx: &mut UIRenderContext,
        viewport: Rect,
        font: f32,
        style: ResolvedInputStyle,
    ) {
        self.layout_textarea(viewport, font, |text| ctx.measure_text(text, font));
        let view = self.textarea.viewport;
        let height = self.textarea.line_height;
        let color = style
            .surface
            .text
            .color
            .unwrap_or(ctx.theme.colors.text_primary);
        let first = (self.textarea.scroll_y / height).floor() as usize;
        let capacity = (view.height / height).ceil() as usize + 1;
        let display = self.text_display();
        ctx.push_clip(view);
        for (index, line) in self
            .textarea
            .lines
            .iter()
            .enumerate()
            .skip(first)
            .take(capacity)
        {
            let y = view.y + index as f32 * height - self.textarea.scroll_y;
            if display.preedit.is_none()
                && let Some((start, end)) = self.selection_range
            {
                let begin = start.max(line.start);
                let finish = end.min(line.end);
                if finish > begin {
                    let left = line.offsets[begin - line.start];
                    let right = line.offsets[finish - line.start];
                    let selection_color = self.selection_feedback_color(ctx);
                    Self::render_feedback(
                        ctx,
                        Rect::new(view.x + left, y, right - left, height),
                        view,
                        StyleProps::new().background(selection_color),
                    );
                }
            }
            // 同一软换行可包含正文、预编辑、后续正文，按行切片而非覆盖正文。
            let (start, end) = display.preedit.unwrap_or((line.end, line.end));
            for (begin, finish, composing) in [
                (line.start, line.end.min(start), false),
                (line.start.max(start), line.end.min(end), true),
                (line.start.max(end), line.end, false),
            ] {
                if begin >= finish {
                    continue;
                }
                let x = view.x + line.offsets[begin - line.start];
                let tint = if composing {
                    [color[0], color[1], color[2], 0.65]
                } else {
                    color
                };
                Self::render_text(
                    ctx,
                    display.slice(begin, finish),
                    x,
                    y + height * 0.5,
                    TextAlign::Left,
                    TextBaseline::Middle,
                    StyleProps::new().color(tint).font_size(font),
                );
                if composing {
                    let width =
                        line.offsets[finish - line.start] - line.offsets[begin - line.start];
                    Self::render_feedback(
                        ctx,
                        Rect::new(x, y + height - 1.0, width, 1.0),
                        view,
                        StyleProps::new().background(tint),
                    );
                }
            }
        }
        if self.placeholder_is_visible() {
            Self::render_text(
                ctx,
                &self.config.placeholder,
                view.x,
                view.y + height * 0.5,
                TextAlign::Left,
                TextBaseline::Middle,
                StyleProps::new()
                    .color(style.placeholder_color)
                    .font_size(font),
            );
        }
        if self.caret_is_visible() {
            let caret = self.textarea.caret_local(display.caret);
            Self::render_feedback(ctx, caret, view, style.cursor_style);
        }
        ctx.pop_clip();
        if let Some(metrics) = self.textarea_scrollbar() {
            let track = ctx.theme.colors.bg_elevated;
            let thumb = ctx.theme.colors.border;
            Self::render_feedback(
                ctx,
                metrics.track,
                viewport,
                StyleProps::new().background(track),
            );
            Self::render_feedback(
                ctx,
                metrics.thumb,
                viewport,
                StyleProps::new().background(thumb),
            );
        }
    }
    pub(in crate::data_entry::input) fn textarea_scrollbar(&self) -> Option<VerticalScrollMetrics> {
        let view = self.textarea.viewport;
        VerticalScrollMetrics::new(
            Rect::new(view.right() + 3.0, view.y, 7.0, view.height),
            view.height + self.textarea.max_offset,
            self.textarea.scroll_y,
        )
    }
}
