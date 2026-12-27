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
        let bar = self.bar_rect();
        let width = self.size.0.max(0.);
        let height = self.size.1.max(0.);
        match self.config.tab_placement {
            TabPlacement::Top => Rect::new(0., bar.height, width, height - bar.height),
            TabPlacement::Bottom => Rect::new(0., 0., width, height - bar.height),
            TabPlacement::Start => Rect::new(bar.width, 0., width - bar.width, height),
            TabPlacement::End => Rect::new(0., 0., width - bar.width, height),
        }
    }

    pub(super) fn get_tab_padding(&self) -> (f32, f32) {
        match self.config.tab_type {
            TabType::Line => {
                let (x, y) = match self.config.size {
                    Size::Small => self.theme.horizontal_item_padding_sm,
                    Size::Middle => self.theme.horizontal_item_padding,
                    Size::Large => self.theme.horizontal_item_padding_lg,
                };
                // 焦点线内缩 2 DIP，文字与边框之间还需保留可见空隙。
                (x.max(if self.vertical() { 10. } else { 6. }), y)
            }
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

    pub(super) fn vertical(&self) -> bool {
        matches!(
            self.config.tab_placement,
            TabPlacement::Start | TabPlacement::End
        )
    }

    /// 侧栏默认占三行高度的宽度（DIP），给正文至少保留一半可用宽度。
    pub(super) fn bar_rect(&self) -> Rect {
        let (w, h) = (self.size.0.max(0.), self.size.1.max(0.));
        let row = self.get_tab_bar_height().max(0.);
        let side = (3. * row).min(w * 0.5);
        match self.config.tab_placement {
            TabPlacement::Top => Rect::new(0., 0., w, row.min(h)),
            TabPlacement::Bottom => Rect::new(0., (h - row).max(0.), w, row.min(h)),
            TabPlacement::Start => Rect::new(0., 0., side, h),
            TabPlacement::End => Rect::new(w - side, 0., side, h),
        }
    }

    pub(super) fn close_rect(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.right() - self.get_tab_padding().0 - 14.,
            rect.y + (rect.height - 14.) / 2.,
            14.,
            14.,
        )
    }
}
