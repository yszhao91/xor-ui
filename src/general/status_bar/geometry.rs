//! 字形度量与左右状态空间分配；绘制和命中共享这一组有界矩形。
use super::{StatusBar, StatusBarItem, StatusBarItemPlacement, StatusBarItemTone};
use crate::core::Rect;

impl StatusBar {
    fn visible_indices(&self, placement: StatusBarItemPlacement) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                (item.placement == placement && self.size.0 >= item.min_visible_width)
                    .then_some(index)
            })
            .collect()
    }

    fn text_width(&self, item: &StatusBarItem, text: &str) -> f32 {
        let size = self
            .config
            .text_style_for_tone(item.tone)
            .text
            .font_size
            .unwrap_or(self.config.text_size)
            .max(1.0);
        // 字体发现失败时不猜测字符宽度；真实渲染同样没有可用字体。
        self.fonts
            .as_ref()
            .map_or(0.0, |fonts| fonts.shape_text(text, size).width)
    }

    fn item_width(&self, item: &StatusBarItem) -> f32 {
        self.text_width(item, &item.display_text()) + self.item_decoration_width(item)
    }

    fn item_decoration_width(&self, item: &StatusBarItem) -> f32 {
        let icon = if item.icon.is_some() {
            self.config.icon_size() + 4.0
        } else {
            0.0
        };
        icon + self.config.item_padding().horizontal().max(0.0)
    }

    fn minimum_item_width(&self, item: &StatusBarItem) -> f32 {
        (self.text_width(item, "…") + self.item_decoration_width(item)).max(1.0)
    }

    /// 右组从最右端保留关键状态；左组优先工作状态，静音指导最后分配空间。
    /// 过长条目只压缩呈现矩形，完整字符串仍保存在原条目里。
    pub(super) fn item_rects(&self) -> Vec<(usize, Rect)> {
        let start = self.config.padding_left().min(self.size.0);
        let end = (self.size.0 - self.config.padding_right())
            .max(start)
            .min(self.size.0);
        let available = (end - start).max(0.0);
        let gap = self.config.gap.max(0.0);
        let mut left = self.visible_indices(StatusBarItemPlacement::Left);
        let right = self.visible_indices(StatusBarItemPlacement::Right);
        let right_minimum = right
            .last()
            .map_or(0.0, |index| self.minimum_item_width(&self.items[*index]));
        let right_budget = if left.is_empty() {
            available
        } else {
            (available * 0.45).max(right_minimum).min(available)
        };
        let mut right_rects = Vec::new();
        let mut right_x = end;
        for index in right.into_iter().rev() {
            let item = &self.items[index];
            let used = end - right_x;
            let spacing = if right_rects.is_empty() { 0.0 } else { gap };
            let remaining = (right_budget - used - spacing).max(0.0);
            let width = self.item_width(item).min(remaining);
            if width < self.minimum_item_width(item) {
                continue;
            }
            right_x -= spacing + width;
            right_rects.push((index, Rect::new(right_x, 0.0, width, self.size.1)));
        }
        right_rects.reverse();
        let left_end = if right_rects.is_empty() {
            end
        } else {
            (right_x - gap).max(start)
        };
        let left_budget = (left_end - start).max(0.0);
        // 单个长文档名称不能独占左侧；其他工作指标和当前工具仍有可读空间。
        let maximum_item = (left_budget * 0.45).max(96.0);
        left.sort_by_key(|index| self.items[*index].tone == StatusBarItemTone::Muted);
        let mut widths = Vec::new();
        let mut remaining = left_budget;
        for index in left {
            let item = &self.items[index];
            let spacing = if widths.is_empty() { 0.0 } else { gap };
            let width = self
                .item_width(item)
                .min(maximum_item)
                .min((remaining - spacing).max(0.0));
            if width < self.minimum_item_width(item) {
                continue;
            }
            widths.push((index, width));
            remaining -= spacing + width;
        }
        widths.sort_by_key(|(index, _)| *index);
        let mut rects = Vec::new();
        let mut x = start;
        for (index, width) in widths {
            rects.push((index, Rect::new(x, 0.0, width, self.size.1)));
            x += width + gap;
        }
        rects.extend(right_rects);
        rects
    }

    pub(super) fn group_rects(&self, placement: StatusBarItemPlacement) -> Vec<(usize, Rect)> {
        self.item_rects()
            .into_iter()
            .filter(|(index, _)| self.items[*index].placement == placement)
            .collect()
    }
}
