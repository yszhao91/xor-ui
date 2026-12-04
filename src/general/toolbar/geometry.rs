//! 原工具栏几何与命中，组样式只投影尺寸，不删除原语义名称。
use super::groups::ToolbarGroupStyle;
use super::*;
impl Toolbar {
    pub(crate) fn measure_width(items: &[ToolbarItem], config: &ToolbarConfig) -> Option<f32> {
        if config.appearance == ToolbarAppearance::GroupFlow {
            return Some(320.0);
        }
        if matches!(
            config.appearance,
            ToolbarAppearance::Vertical | ToolbarAppearance::NavigationRail
        ) {
            return Some(
                items.iter().map(Self::item_width).fold(0.0_f32, f32::max) + config.padding_x * 2.0,
            );
        }
        if matches!(
            config.appearance,
            ToolbarAppearance::Grouped | ToolbarAppearance::Ribbon
        ) {
            return super::group_span::measure(items, config);
        }
        let styles = Self::styles_for_items(items);
        let item_widths: f32 = items
            .iter()
            .enumerate()
            .map(|(index, item)| match item.kind {
                ToolbarItemKind::Separator => 1.0,
                ToolbarItemKind::GroupLabel if config.appearance.has_groups() => 0.0,
                _ => Self::presented_width(item, styles[index]),
            })
            .sum();
        let slots = items
            .iter()
            .filter(|item| {
                !config.appearance.has_groups() || item.kind != ToolbarItemKind::GroupLabel
            })
            .count();
        let gaps = config.gap * slots.saturating_sub(1) as f32;
        Some(config.padding_x * 2.0 + item_widths + gaps)
    }

    pub(super) fn item_rects(&self) -> Vec<(usize, Rect)> {
        // 竖向命中不读取组风格；直接复用原几何，绘制仍保留item_layouts。
        if matches!(
            self.config.appearance,
            ToolbarAppearance::Vertical | ToolbarAppearance::NavigationRail
        ) {
            return self.vertical_item_rects();
        }
        self.item_layouts()
            .into_iter()
            .map(|(index, rect, _)| (index, rect))
            .collect()
    }
    pub(super) fn item_layouts(&self) -> Vec<(usize, Rect, ToolbarGroupStyle)> {
        let styles = self.group_styles();
        self.item_rects_for(&styles)
            .into_iter()
            .map(|(index, rect)| (index, rect, styles[index]))
            .collect()
    }
    fn item_rects_for(&self, styles: &[ToolbarGroupStyle]) -> Vec<(usize, Rect)> {
        if self.config.appearance == ToolbarAppearance::GroupFlow {
            return self.flow_rects();
        }

        if matches!(
            self.config.appearance,
            ToolbarAppearance::Vertical | ToolbarAppearance::NavigationRail
        ) {
            return self.vertical_item_rects();
        }
        if self.config.appearance == ToolbarAppearance::Ribbon {
            return self.ribbon_item_rects(styles);
        }
        if self.config.appearance == ToolbarAppearance::Grouped {
            return self.grouped_item_rects(styles);
        }
        let mut rects = vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.items.len()];
        let mut start_x = self.config.padding_x;
        let mut end_x = (self.size.0 - self.config.padding_x).max(self.config.padding_x);
        let y = ((self.size.1 - self.config.button_height) / 2.0).max(0.0);

        for (index, item) in self.items.iter().enumerate() {
            if item.placement.is_end() {
                continue;
            }
            let width = Self::presented_width(item, styles[index]);
            let height = if styles[index] == ToolbarGroupStyle::IconsOnly {
                28.0_f32.min(self.config.button_height)
            } else {
                self.config.button_height
            };
            rects[index] = Self::make_item_rect(item, start_x, y, width, height);
            start_x += width + self.config.gap;
        }

        for (index, item) in self.items.iter().enumerate().rev() {
            if !item.placement.is_end() {
                continue;
            }
            let width = Self::presented_width(item, styles[index]);
            end_x -= width;
            rects[index] = Self::make_item_rect(item, end_x, y, width, self.config.button_height);
            end_x -= self.config.gap;
        }

        rects.into_iter().enumerate().collect()
    }

    pub(super) fn item_width(item: &ToolbarItem) -> f32 {
        match item.kind {
            ToolbarItemKind::Separator => 1.0,
            _ => item.width.max(24.0),
        }
    }

    pub(super) fn make_item_rect(
        item: &ToolbarItem,
        x: f32,
        y: f32,
        width: f32,
        button_height: f32,
    ) -> Rect {
        if item.kind == ToolbarItemKind::Separator {
            Rect::new(x, y + 5.0, 1.0, (button_height - 10.0).max(1.0))
        } else {
            Rect::new(x, y, width, button_height)
        }
    }

    pub fn item_rect(&self, key: &str) -> Option<Rect> {
        self.item_rects().into_iter().find_map(|(index, rect)| {
            self.items
                .get(index)
                .filter(|item| item.key == key)
                .map(|_| rect)
        })
    }

    pub(super) fn item_key_at_local_point(
        &self,
        point: Point,
        include_disabled: bool,
    ) -> Option<&str> {
        if self.viewport.is_some_and(|rect| !rect.contains(point)) {
            return None;
        }
        if matches!(
            self.config.appearance,
            ToolbarAppearance::Vertical | ToolbarAppearance::NavigationRail
        ) {
            let mut first = None;
            self.visit_vertical_item_rects(|index, rect| {
                if self.hit_key(index, rect, point, include_disabled).is_some()
                    && first.is_none_or(|previous| index < previous)
                {
                    first = Some(index);
                }
            });
            // 原Vec按索引查首个命中；共享边界也不能改成回调先后顺序。
            return first.map(|index| self.items[index].key.as_str());
        }
        self.item_rects()
            .into_iter()
            .find_map(|(index, rect)| self.hit_key(index, rect, point, include_disabled))
    }

    fn hit_key(
        &self,
        index: usize,
        rect: Rect,
        point: Point,
        include_disabled: bool,
    ) -> Option<&str> {
        let item = self.items.get(index)?;
        if !self.supports_action(item)
            || (!include_disabled && item.disabled)
            || rect.width <= 0.0
            || rect.height <= 0.0
            || !rect.contains(point)
        {
            None
        } else {
            Some(item.key.as_str())
        }
    }

    pub(super) fn item_key_at_event(&self, event: &UiEvent) -> Option<String> {
        self.transform
            .event_point_to_local(event)
            .and_then(|local| self.item_key_at_local_point(local, false))
            .map(str::to_owned)
    }
}
