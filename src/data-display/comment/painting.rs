//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Comment {
    pub(super) fn text_lines(&self) -> Vec<&str> {
        if self.config.content.is_empty() {
            vec![""]
        } else {
            self.config.content.lines().collect()
        }
    }

    pub(super) fn content_x() -> f32 {
        PADDING_X + AVATAR_SIZE + AVATAR_GAP
    }

    pub(super) fn render_comment_at(
        &self,
        ctx: &mut UIRenderContext,
        origin: Point,
        width: f32,
        depth: usize,
    ) {
        let theme = current_theme();
        let own_height = self.own_height();
        let rect = Rect::new(origin.x, origin.y, width, own_height);
        let bg = if depth == 0 {
            theme.colors.bg_container
        } else {
            theme.colors.bg_layout
        };

        ctx.fill_rounded_rect(rect, rect.width, rect.height, 8.0, bg);
        ctx.stroke_rounded_rect(rect, 8.0, 1.0, theme.colors.border_secondary, None);

        let avatar = Rect::new(
            origin.x + PADDING_X,
            origin.y + PADDING_Y,
            AVATAR_SIZE,
            AVATAR_SIZE,
        );
        ctx.fill_rounded_rect(
            avatar,
            avatar.width,
            avatar.height,
            AVATAR_SIZE / 2.0,
            theme.colors.primary_bg,
        );
        ctx.draw_text(
            &avatar_label(&self.config.author),
            Point::new(
                avatar.x + avatar.width / 2.0,
                avatar.y + avatar.height / 2.0,
            ),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.primary,
            13.0,
        );

        let content_x = origin.x + Self::content_x();
        let content_width = (width - Self::content_x() - PADDING_X).max(0.0);
        let author = if self.config.author.is_empty() {
            "Anonymous"
        } else {
            &self.config.author
        };
        ctx.draw_text(
            author,
            Point::new(content_x, origin.y + PADDING_Y),
            TextAlign::Left,
            TextBaseline::Top,
            theme.colors.text_primary,
            13.0,
        );
        if !self.config.datetime.is_empty() {
            ctx.draw_text(
                &self.config.datetime,
                Point::new(origin.x + width - PADDING_X, origin.y + PADDING_Y),
                TextAlign::Right,
                TextBaseline::Top,
                theme.colors.text_tertiary,
                12.0,
            );
        }

        let text_color = if self.config.content.is_empty() {
            theme.colors.text_tertiary
        } else {
            theme.colors.text_secondary
        };
        for (line_index, line) in self.text_lines().iter().enumerate() {
            let text = if self.config.content.is_empty() {
                "No comment"
            } else {
                line
            };
            ctx.draw_text(
                text,
                Point::new(
                    content_x,
                    origin.y + PADDING_Y + HEADER_HEIGHT + line_index as f32 * LINE_HEIGHT,
                ),
                TextAlign::Left,
                TextBaseline::Top,
                text_color,
                13.0,
            );
        }

        for (action, (_, rect)) in self.actions.iter().zip(self.action_rects_at(origin)) {
            let hovered = self.hovered_action.as_deref() == Some(action.key().as_str());
            let pressed = self.pressed_action.as_deref() == Some(action.key().as_str());
            let bg = if action.disabled {
                theme.colors.bg_layout
            } else if pressed {
                theme.colors.primary_bg_hover
            } else if hovered {
                theme.colors.component_hover
            } else {
                theme.colors.bg_container
            };
            let text = if action.disabled {
                theme.colors.text_disabled
            } else if action.danger {
                theme.colors.error
            } else if hovered || pressed {
                theme.colors.primary
            } else {
                theme.colors.text_secondary
            };
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
            ctx.stroke_rounded_rect(rect, 4.0, 1.0, theme.colors.border_secondary, None);
            ctx.draw_text(
                &action.label,
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                text,
                12.0,
            );
        }

        if content_width > 0.0 && self.hovered && depth == 0 {
            ctx.fill_rounded_rect(
                Rect::new(content_x, rect.bottom() - 2.0, content_width, 2.0),
                content_width,
                2.0,
                1.0,
                theme.colors.primary_bg,
            );
        }

        if !self.replies.is_empty() {
            let reply_width = (width - REPLY_INDENT).max(MIN_WIDTH);
            let mut y = origin.y + own_height + REPLY_GAP;
            for reply in &self.replies {
                reply.render_comment_at(
                    ctx,
                    Point::new(origin.x + REPLY_INDENT, y),
                    reply_width,
                    depth + 1,
                );
                y += reply.total_height_for_width(reply_width) + REPLY_GAP;
            }
        }
    }
}
