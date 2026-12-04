//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Calendar {
    pub(super) fn title_text(&self) -> String {
        match self.config.mode {
            CalendarMode::Month => format!("{} / {:02}", self.view_year, self.view_month),
            CalendarMode::Year => self.view_year.to_string(),
        }
    }

    pub(super) fn render_icon_button(
        &self,
        ctx: &mut UIRenderContext,
        control: CalendarControl,
        rect: Rect,
        icon: SemanticIcon,
    ) {
        let theme = current_theme();
        let hovered = self.hovered_control == Some(control);
        let bg = if hovered {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
        ctx.stroke_rounded_rect(rect, 4.0, 1.0, theme.colors.border_secondary, None);
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(rect.x + 7.0, rect.y + 7.0),
            14.0,
            theme.colors.text_primary,
        );
    }

    pub(super) fn render_header(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let header = self.header_rect();
        ctx.fill_rounded_rect(
            header,
            header.width,
            header.height,
            8.0,
            theme.colors.bg_elevated,
        );
        ctx.fill_rounded_rect(
            Rect::new(0.0, HEADER_HEIGHT - 1.0, self.size.0, 1.0),
            self.size.0,
            1.0,
            0.0,
            theme.colors.border_secondary,
        );

        self.render_icon_button(
            ctx,
            CalendarControl::Prev,
            self.prev_rect(),
            SemanticIcon::ChevronLeft,
        );
        self.render_icon_button(
            ctx,
            CalendarControl::Next,
            self.next_rect(),
            SemanticIcon::ChevronRight,
        );

        ctx.draw_text(
            &self.title_text(),
            Point::new(self.size.0 / 2.0, HEADER_HEIGHT / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.text_primary,
            15.0,
        );

        self.render_text_button(
            ctx,
            CalendarControl::Mode,
            self.mode_rect(),
            self.mode_label(),
        );
        self.render_text_button(ctx, CalendarControl::Today, self.today_rect(), "Today");
    }

    pub(super) fn mode_label(&self) -> &'static str {
        match self.config.mode {
            CalendarMode::Month => "Year",
            CalendarMode::Year => "Month",
        }
    }

    pub(super) fn render_text_button(
        &self,
        ctx: &mut UIRenderContext,
        control: CalendarControl,
        rect: Rect,
        label: &str,
    ) {
        let theme = current_theme();
        let hovered = self.hovered_control == Some(control);
        let bg = if hovered {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
        ctx.stroke_rounded_rect(rect, 4.0, 1.0, theme.colors.border_secondary, None);
        ctx.draw_text(
            label,
            Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.text_primary,
            12.0,
        );
    }

    pub(super) fn render_month_view(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let weekday = self.weekday_rect();
        let cell_width = weekday.width / 7.0;
        for (index, label) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .enumerate()
        {
            ctx.draw_text(
                label,
                Point::new(
                    weekday.x + index as f32 * cell_width + cell_width / 2.0,
                    weekday.y + weekday.height / 2.0,
                ),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                12.0,
            );
        }

        for (date, in_view_month, rect) in self.date_rects() {
            let selected = self.selected_date == Some(date);
            let hovered = self.hovered_date == Some(date);
            let today = self.today == date;
            let bg = if selected {
                theme.colors.primary
            } else if hovered {
                theme.colors.component_hover
            } else if in_view_month {
                theme.colors.bg_container
            } else {
                theme.colors.bg_layout
            };
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, bg);
            if today && !selected {
                ctx.stroke_rounded_rect(
                    Rect::new(
                        rect.x + 5.0,
                        rect.y + 5.0,
                        rect.width - 10.0,
                        rect.height - 10.0,
                    ),
                    6.0,
                    1.0,
                    theme.colors.primary,
                    None,
                );
            }
            ctx.fill_rounded_rect(
                Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0),
                rect.width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );

            let text = if selected {
                [1.0, 1.0, 1.0, 1.0]
            } else if in_view_month {
                theme.colors.text_primary
            } else {
                theme.colors.text_disabled
            };
            ctx.draw_text(
                &date.day.to_string(),
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                text,
                13.0,
            );
        }
    }

    pub(super) fn render_year_view(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        for (month, rect) in self.month_rects() {
            let selected = self
                .selected_date
                .is_some_and(|date| date.year == self.view_year && date.month == month);
            let hovered = self.hovered_month == Some(month);
            let current = self.today.year == self.view_year && self.today.month == month;
            let bg = if selected {
                theme.colors.primary
            } else if hovered {
                theme.colors.component_hover
            } else if current {
                theme.colors.primary_bg
            } else {
                theme.colors.bg_container
            };
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 6.0, bg);
            ctx.stroke_rounded_rect(rect, 6.0, 1.0, theme.colors.border_secondary, None);
            ctx.draw_text(
                MONTH_NAMES[(month - 1) as usize],
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                if selected {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    theme.colors.text_primary
                },
                13.0,
            );
        }
    }
}
