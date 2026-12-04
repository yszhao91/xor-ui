//! 原Select的geometry职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn control_height(&self) -> f32 {
        self.size.1.max(0.0)
    }

    pub(super) fn control_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.control_height())
    }

    pub(super) fn dropdown_y(&self) -> f32 {
        self.dropdown_bounds().y
    }

    pub(super) fn search_row_height(&self) -> f32 {
        if self.config.show_search {
            SEARCH_ROW_HEIGHT
        } else {
            0.0
        }
    }

    pub(super) fn filtered_option_indices(&self) -> Vec<usize> {
        let needle = self.search_text.trim().to_lowercase();
        if !self.config.show_search || needle.is_empty() {
            return (0..self.config.options.len()).collect();
        }

        self.config
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| {
                option.label.to_lowercase().contains(&needle)
                    || option.value.to_lowercase().contains(&needle)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// 提供真实逻辑窗口尺寸，允许尚未绘制的嵌入选择器正确打开弹层。
    pub fn set_popup_viewport(&mut self, width: f32, height: f32) {
        if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
            self.popup_viewport = Some((width, height));
            self.popup_scroll_row = self.effective_scroll_row();
        }
    }

    pub(crate) fn popup_contains_world_point(&self, point: Point) -> bool {
        self.is_open
            && self
                .transform
                .local_rect_to_world(self.dropdown_bounds())
                .contains(point)
    }

    pub(super) fn option_height(&self, index: usize) -> f32 {
        if self.config.options[index].description.is_some() {
            48.0
        } else {
            OPTION_HEIGHT
        }
    }

    pub(super) fn options_viewport_height(&self) -> f32 {
        (self.dropdown_bounds().height - self.search_row_height()).max(0.0)
    }

    /// 行偏移仍是唯一持久状态；混合行高的最后一页由真实高度反推。
    pub(super) fn max_scroll_row(&self) -> usize {
        let filtered = self.filtered_option_indices();
        let available = self.options_viewport_height();
        let mut height = 0.0;
        let mut count = 0;
        for index in filtered.iter().rev() {
            let next = self.option_height(*index);
            if count > 0 && height + next > available {
                break;
            }
            height += next;
            count += 1;
        }
        filtered.len().saturating_sub(count)
    }

    pub(super) fn effective_scroll_row(&self) -> usize {
        self.popup_scroll_row.min(self.max_scroll_row())
    }

    pub(super) fn max_visible_options(&self) -> usize {
        self.visible_option_indices().len().max(1)
    }

    pub(super) fn visible_option_indices(&self) -> Vec<usize> {
        let available = self.options_viewport_height();
        let mut height = 0.0;
        let mut visible = Vec::new();
        for index in self
            .filtered_option_indices()
            .into_iter()
            .skip(self.effective_scroll_row())
        {
            let next = self.option_height(index);
            if !visible.is_empty() && height + next > available {
                break;
            }
            visible.push(index);
            height += next;
        }
        visible
    }

    /// 绘制、二行说明命中与鼠标选择使用完全相同的候选行矩形。
    pub(super) fn visible_option_rects(&self) -> Vec<(usize, Rect)> {
        let popup = self.dropdown_bounds();
        let mut y = popup.y + self.search_row_height();
        self.visible_option_indices()
            .into_iter()
            .map(|index| {
                let height = self.option_height(index);
                let rect = Rect::new(popup.x, y, popup.width, height);
                y += height;
                (index, rect)
            })
            .collect()
    }

    pub(super) fn dropdown_height(&self) -> f32 {
        let content = self
            .filtered_option_indices()
            .into_iter()
            .map(|index| self.option_height(index))
            .sum::<f32>();
        (self.search_row_height() + content.max(OPTION_HEIGHT)).min(MAX_DROPDOWN_HEIGHT)
    }

    pub(super) fn dropdown_bounds(&self) -> Rect {
        let natural_height = self.dropdown_height();
        let Some((viewport_width, viewport_height)) = self.popup_viewport else {
            return Rect::new(
                0.0,
                self.control_height() + DROPDOWN_GAP,
                self.size.0,
                natural_height,
            );
        };
        // 控件与弹层命中仍处于相同局部空间；只把窗口边界投影回来，不增加布局高度。
        let control = self.transform.local_rect_to_world(self.control_bounds());
        let (origin_x, origin_y) = self.transform.local_to_world(0.0, 0.0);
        let margin = 4.0;
        let width = self
            .size
            .0
            .max(160.0)
            .min((viewport_width - margin * 2.0).max(0.0));
        let below = (viewport_height - margin - control.bottom() - DROPDOWN_GAP).max(0.0);
        let above = (control.y - margin - DROPDOWN_GAP).max(0.0);
        let upward = natural_height > below && above > below;
        let height = natural_height.min(if upward { above } else { below });
        let world_y = if upward {
            control.y - DROPDOWN_GAP - height
        } else {
            control.bottom() + DROPDOWN_GAP
        };
        let world_x = control
            .x
            .clamp(margin, (viewport_width - margin - width).max(margin));
        Rect::new(world_x - origin_x, world_y - origin_y, width, height)
    }

    pub(super) fn clear_rect(&self) -> Rect {
        let padding_x = self.config.size.select_padding_x();
        Rect::new(
            self.size.0 - padding_x - CLEAR_SIZE - 16.0,
            (self.control_height() - CLEAR_SIZE) / 2.0,
            CLEAR_SIZE,
            CLEAR_SIZE,
        )
    }

    pub(super) fn show_clear(&self) -> bool {
        self.config.allow_clear
            && !self.config.disabled
            && !self.selected_indices.is_empty()
            && matches!(self.state, SelectState::Hover | SelectState::Focus)
    }

    pub(super) fn overlay_bounds(&self) -> Rect {
        let control = self.control_bounds();
        let dropdown = self.dropdown_bounds();
        let left = control.x.min(dropdown.x);
        let top = control.y.min(dropdown.y);
        self.transform.local_rect_to_world(Rect::new(
            left,
            top,
            control.right().max(dropdown.right()) - left,
            control.bottom().max(dropdown.bottom()) - top,
        ))
    }

    pub(super) fn option_index_at_local_point(&self, point: Point) -> Option<usize> {
        if !self.is_open || !self.dropdown_bounds().contains(point) {
            return None;
        }

        let options_top = self.dropdown_y() + self.search_row_height();
        if point.y < options_top {
            return None;
        }

        self.visible_option_rects()
            .into_iter()
            .find_map(|(index, rect)| rect.contains(point).then_some(index))
    }
}
