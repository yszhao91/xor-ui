//! 原Select的selection职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub fn set_value(&mut self, value: impl AsRef<str>) {
        let value = value.as_ref();
        self.selected_indices = self
            .config
            .options
            .iter()
            .position(|option| option.value == value)
            .map(|index| vec![index])
            .unwrap_or_default();
    }

    pub fn set_values<I, S>(&mut self, values: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let values: Vec<String> = values
            .into_iter()
            .map(|value| value.as_ref().to_string())
            .collect();
        self.selected_indices.clear();

        for value in values {
            if let Some(index) = self
                .config
                .options
                .iter()
                .position(|option| option.value == value)
                && !self.selected_indices.contains(&index)
            {
                self.selected_indices.push(index);
            }
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_indices.clear();
        self.search_text.clear();
        self.hovered_index = None;
    }

    pub fn selected_value(&self) -> Option<&str> {
        self.selected_indices
            .first()
            .and_then(|index| self.config.options.get(*index))
            .map(|option| option.value.as_str())
    }

    pub fn get_selected_values(&self) -> Vec<String> {
        self.selected_indices
            .iter()
            .filter_map(|&index| self.config.options.get(index))
            .map(|option| option.value.clone())
            .collect()
    }

    pub fn get_selected_labels(&self) -> Vec<String> {
        self.selected_indices
            .iter()
            .filter_map(|&index| self.config.options.get(index))
            .map(|option| option.label.clone())
            .collect()
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected_indices.contains(&index)
    }

    pub(super) fn first_enabled_visible_index(&self) -> Option<usize> {
        self.filtered_option_indices()
            .into_iter()
            .find(|index| !self.config.options[*index].disabled)
    }

    pub(super) fn move_hover(&mut self, delta: isize) {
        let enabled: Vec<usize> = self
            .filtered_option_indices()
            .into_iter()
            .filter(|index| !self.config.options[*index].disabled)
            .collect();
        if enabled.is_empty() {
            self.hovered_index = None;
            return;
        }

        let current = self
            .hovered_index
            .and_then(|hovered| enabled.iter().position(|index| *index == hovered))
            .unwrap_or(0) as isize;
        let next = (current + delta).rem_euclid(enabled.len() as isize) as usize;
        self.hovered_index = Some(enabled[next]);
        self.ensure_hover_visible();
    }

    pub(super) fn ensure_hover_visible(&mut self) {
        let filtered = self.filtered_option_indices();
        if let Some(position) = self
            .hovered_index
            .and_then(|index| filtered.iter().position(|candidate| *candidate == index))
        {
            let capacity = self.max_visible_options();
            let start = self.effective_scroll_row();
            self.popup_scroll_row = if position < start {
                position
            } else if position >= start + capacity {
                let mut row = position;
                let mut height = self.option_height(filtered[position]);
                while row > 0
                    && height + self.option_height(filtered[row - 1])
                        <= self.options_viewport_height()
                {
                    row -= 1;
                    height += self.option_height(filtered[row]);
                }
                row
            } else {
                start
            };
        } else {
            self.popup_scroll_row = self.effective_scroll_row();
        }
    }

    pub(super) fn scroll_popup(&mut self, delta: f32, wheel_type: crate::core::WheelType) {
        let step = match wheel_type {
            crate::core::WheelType::Line => delta.abs().ceil(),
            crate::core::WheelType::Page => self.max_visible_options() as f32,
            crate::core::WheelType::Pixel => {
                let height = self
                    .visible_option_indices()
                    .first()
                    .map_or(OPTION_HEIGHT, |index| self.option_height(*index));
                (delta.abs() / height).ceil()
            }
        }
        .max(1.0) as usize;
        self.popup_scroll_row = if delta < 0.0 {
            self.effective_scroll_row().saturating_add(step)
        } else {
            self.effective_scroll_row().saturating_sub(step)
        };
        self.popup_scroll_row = self.effective_scroll_row();
        self.hovered_index = None;
    }

    pub(super) fn select_option(&mut self, ctx: &mut EventCtx, index: usize) -> bool {
        let Some(option) = self.config.options.get(index) else {
            return false;
        };
        if option.disabled {
            return false;
        }

        match self.config.mode {
            SelectMode::Single => {
                self.selected_indices = vec![index];
                self.overlay.close(ctx, &mut self.is_open);
                self.search_text.clear();
            }
            SelectMode::Multiple | SelectMode::Tags => {
                if let Some(position) = self
                    .selected_indices
                    .iter()
                    .position(|selected| *selected == index)
                {
                    self.selected_indices.remove(position);
                } else {
                    self.selected_indices.push(index);
                }
            }
        }
        self.state = SelectState::Focus;
        true
    }

    pub(super) fn commit_search_as_tag(&mut self) -> bool {
        if !matches!(self.config.mode, SelectMode::Tags) {
            return false;
        }

        let label = self.search_text.trim();
        if label.is_empty() {
            return false;
        }

        let index = if let Some(index) = self
            .config
            .options
            .iter()
            .position(|option| option.value == label || option.label == label)
        {
            index
        } else {
            self.config
                .options
                .push(SelectOption::new(label.to_string(), label.to_string()));
            self.config.options.len() - 1
        };

        if !self.selected_indices.contains(&index) {
            self.selected_indices.push(index);
        }
        self.search_text.clear();
        self.hovered_index = None;
        true
    }

    pub(super) fn display_text(&self) -> String {
        if self.config.show_search && self.is_open && !self.search_text.is_empty() {
            return self.search_text.clone();
        }

        if self.selected_indices.is_empty() {
            return self.config.placeholder.clone();
        }

        match self.config.mode {
            SelectMode::Single => self
                .selected_indices
                .first()
                .and_then(|index| self.config.options.get(*index))
                .map(|option| option.label.clone())
                .unwrap_or_else(|| self.config.placeholder.clone()),
            SelectMode::Multiple | SelectMode::Tags => {
                format!("已选择 {} 项", self.selected_indices.len())
            }
        }
    }
}
