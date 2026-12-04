use super::*;

impl ScrollView {
    pub(super) fn get_vertical_scrollbar_rect(&self) -> Option<Rect> {
        if !matches!(
            self.config.direction,
            ScrollDirection::Vertical | ScrollDirection::Both
        ) {
            return None;
        }
        crate::layout::scrollbar::VerticalScrollMetrics::new(
            Rect::new(
                self.size.0 - self.config.scrollbar.width,
                0.0,
                self.config.scrollbar.width,
                self.size.1,
            ),
            self.content_size.1,
            self.scroll_offset.y,
        )
        .map(|metrics| metrics.thumb)
    }

    pub(super) fn get_horizontal_scrollbar_rect(&self) -> Option<Rect> {
        if !matches!(
            self.config.direction,
            ScrollDirection::Horizontal | ScrollDirection::Both
        ) || self.content_size.0 <= self.size.0
        {
            return None;
        }

        let scrollbar_width = (self.size.0 / self.content_size.0) * self.size.0;
        let scrollbar_width = scrollbar_width.max(20.0).min(self.size.0.max(0.0));

        let max_scroll = self.content_size.0 - self.size.0;
        let scroll_ratio = if max_scroll > 0.0 {
            self.scroll_offset.x / max_scroll
        } else {
            0.0
        };

        let max_scrollbar_offset = self.size.0 - scrollbar_width;
        let scrollbar_x = scroll_ratio * max_scrollbar_offset;

        Some(Rect {
            x: scrollbar_x,
            y: self.size.1 - self.config.scrollbar.width,
            width: scrollbar_width,
            height: self.config.scrollbar.width,
        })
    }

    pub fn render_scrollbars(&self, ctx: &mut UIRenderContext) {
        let should_show = self.content_size.1 > self.size.1
            || self.content_size.0 > self.size.0
            || self.config.scrollbar.always_show
            || self.scrollbar_visible_timer > 0.0
            || self.dragging_scrollbar.is_some()
            || self.scrollbar_hover.is_some();

        if !should_show {
            return;
        }

        // 渲染垂直滚动条
        if matches!(
            self.config.direction,
            ScrollDirection::Vertical | ScrollDirection::Both
        ) && let Some(scrollbar_rect) = self.get_vertical_scrollbar_rect()
        {
            // 绘制滚动条轨道（本地坐标）
            ctx.fill_rounded_rect(
                Rect {
                    x: scrollbar_rect.x,
                    y: 0.0,
                    width: scrollbar_rect.width,
                    height: self.size.1,
                },
                scrollbar_rect.width,
                self.size.1,
                self.config.scrollbar.width / 2.0,
                self.config.scrollbar.track_color,
            );

            // 绘制滚动条
            let color = if self.dragging_scrollbar.is_some() {
                self.config.scrollbar.active_color
            } else if self.scrollbar_hover == Some(ScrollBarHover::Vertical) {
                self.config.scrollbar.hover_color
            } else {
                self.config.scrollbar.color
            };

            ctx.fill_rounded_rect(
                scrollbar_rect,
                scrollbar_rect.width,
                scrollbar_rect.height,
                self.config.scrollbar.width / 2.0,
                color,
            );
        }

        // 渲染水平滚动条
        if matches!(
            self.config.direction,
            ScrollDirection::Horizontal | ScrollDirection::Both
        ) && let Some(scrollbar_rect) = self.get_horizontal_scrollbar_rect()
        {
            // 绘制滚动条轨道（本地坐标）
            ctx.fill_rounded_rect(
                Rect {
                    x: 0.0,
                    y: scrollbar_rect.y,
                    width: self.size.0,
                    height: scrollbar_rect.height,
                },
                self.size.0,
                scrollbar_rect.height,
                self.config.scrollbar.width / 2.0,
                self.config.scrollbar.track_color,
            );

            // 绘制滚动条
            let color = if self.dragging_scrollbar.is_some() {
                self.config.scrollbar.active_color
            } else if self.scrollbar_hover == Some(ScrollBarHover::Horizontal) {
                self.config.scrollbar.hover_color
            } else {
                self.config.scrollbar.color
            };

            ctx.fill_rounded_rect(
                scrollbar_rect,
                scrollbar_rect.width,
                scrollbar_rect.height,
                self.config.scrollbar.width / 2.0,
                color,
            );
        }
    }
}
