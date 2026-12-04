//! 标签尺寸与溢出几何；绘制和命中使用同一计算。
use super::*;

impl Tabs {
    pub fn get_tab_bar_height(&self) -> f32 {
        match self.config.tab_type {
            TabType::Line => match self.config.size {
                Size::Small => 32.0,
                Size::Middle => 46.0,
                Size::Large => 56.0,
            },
            TabType::Card | TabType::EditableCard => match self.config.size {
                Size::Small => self.theme.card_height_sm,
                Size::Middle => self.theme.card_height,
                Size::Large => self.theme.card_height_lg,
            },
        }
    }

    pub fn get_content_bounds(&self) -> Rect {
        let tab_bar_height = self.get_tab_bar_height();
        match self.config.tab_placement {
            TabPlacement::Top => Rect {
                x: 0.0,
                y: tab_bar_height,
                width: self.size.0,
                height: self.size.1 - tab_bar_height,
            },
            TabPlacement::Bottom => Rect {
                x: 0.0,
                y: 0.0,
                width: self.size.0,
                height: self.size.1 - tab_bar_height,
            },
            TabPlacement::Start => Rect {
                x: tab_bar_height,
                y: 0.0,
                width: self.size.0 - tab_bar_height,
                height: self.size.1,
            },
            TabPlacement::End => Rect {
                x: 0.0,
                y: 0.0,
                width: self.size.0 - tab_bar_height,
                height: self.size.1,
            },
        }
    }

    pub(super) fn get_tab_padding(&self) -> (f32, f32) {
        match self.config.tab_type {
            TabType::Line => match self.config.size {
                Size::Small => self.theme.horizontal_item_padding_sm,
                Size::Middle => self.theme.horizontal_item_padding,
                Size::Large => self.theme.horizontal_item_padding_lg,
            },
            TabType::Card | TabType::EditableCard => match self.config.size {
                Size::Small => self.theme.card_padding_sm,
                Size::Middle => self.theme.card_padding,
                Size::Large => self.theme.card_padding_lg,
            },
        }
    }

    pub(super) fn get_font_size(&self) -> f32 {
        match self.config.size {
            Size::Small => self.theme.title_font_size_sm,
            Size::Middle => self.theme.title_font_size,
            Size::Large => self.theme.title_font_size_lg,
        }
    }

    pub(super) fn calculate_indicator_metrics(&self, tab_x: f32, tab_width: f32) -> (f32, f32) {
        let (position, width) = match &self.config.indicator.size {
            IndicatorSize::Full => (tab_x, tab_width),
            IndicatorSize::Fixed(size) => {
                let pos = match self.config.indicator.align {
                    IndicatorAlign::Start => tab_x,
                    IndicatorAlign::Center => tab_x + (tab_width - size) / 2.0,
                    IndicatorAlign::End => tab_x + tab_width - size,
                };
                (pos, *size)
            }
            IndicatorSize::Offset(offset) => {
                let new_width = tab_width - offset;
                let pos = match self.config.indicator.align {
                    IndicatorAlign::Start => tab_x,
                    IndicatorAlign::Center => tab_x + offset / 2.0,
                    IndicatorAlign::End => tab_x + offset,
                };
                (pos, new_width)
            }
        };
        (position, width)
    }

    pub(super) fn extra_left_width(&self) -> f32 {
        if matches!(
            self.config.tab_bar_extra_content,
            Some(TabBarExtraContent::Both { left: Some(_), .. })
        ) {
            100.0
        } else {
            0.0
        }
    }

    pub(super) fn cached_total_width(&self, gutter: f32) -> f32 {
        let tabs = self.cached_tab_widths.iter().sum::<f32>();
        let gutters = self.cached_tab_widths.len().saturating_sub(1) as f32 * gutter;
        tabs + gutters
    }

    pub(super) fn horizontal_overflow_metrics(
        &self,
        total_width: f32,
        tab_bar_y: f32,
        tab_bar_height: f32,
    ) -> HorizontalOverflowMetrics {
        let extra_left = self.extra_left_width();
        let natural_start = Self::TAB_BAR_MARGIN + extra_left;
        let unreserved_width = (self.size.0 - Self::TAB_BAR_MARGIN * 2.0 - extra_left).max(0.0);
        let overflow = total_width > unreserved_width;
        let controls_width = if overflow {
            Self::OVERFLOW_CONTROL_WIDTH * 2.0
        } else {
            0.0
        };
        let viewport_start = natural_start
            + if overflow {
                Self::OVERFLOW_CONTROL_WIDTH
            } else {
                0.0
            };
        let viewport_width = (unreserved_width - controls_width).max(0.0);
        let tab_start = if self.config.centered && !overflow {
            (self.size.0 - total_width) / 2.0
        } else {
            viewport_start
        };
        let min_scroll = -(total_width - viewport_width).max(0.0);

        HorizontalOverflowMetrics {
            overflow,
            tab_start,
            viewport_start,
            viewport_width,
            min_scroll,
            left_control: Rect::new(
                natural_start,
                tab_bar_y,
                Self::OVERFLOW_CONTROL_WIDTH,
                tab_bar_height,
            ),
            right_control: Rect::new(
                viewport_start + viewport_width,
                tab_bar_y,
                Self::OVERFLOW_CONTROL_WIDTH,
                tab_bar_height,
            ),
        }
    }
}
