//! navigation：复用原类型和状态，保留原执行顺序。
use super::*;

impl Cascader {
    pub(super) fn initial_hover_target(&self) -> Option<CascaderTarget> {
        if !self.selected_path.is_empty() {
            let level = self.selected_path.len() - 1;
            let index = self.selected_path[level];
            return Some(CascaderTarget::Option { level, index });
        }
        self.first_enabled_in_level(0)
            .map(|index| CascaderTarget::Option { level: 0, index })
    }

    pub(super) fn first_enabled_in_level(&self, level: usize) -> Option<usize> {
        let parent_path = self.column_paths().get(level).cloned().unwrap_or_default();
        self.options_at_path(&parent_path)?
            .iter()
            .take(MAX_VISIBLE_ROWS)
            .position(|option| !option.disabled)
    }

    pub(super) fn move_hover(&mut self, delta: isize) -> EventPropagation {
        if !self.is_open {
            return EventPropagation::Continue;
        }
        let (level, current_index) = match self.hovered_option() {
            Some((level, index)) => (level, index),
            None => {
                if let Some(target) = self.initial_hover_target() {
                    self.hovered_target = Some(target);
                    return EventPropagation::Stop;
                }
                return EventPropagation::Continue;
            }
        };
        let parent_path = self.column_paths().get(level).cloned().unwrap_or_default();
        let Some(options) = self.options_at_path(&parent_path) else {
            return EventPropagation::Continue;
        };
        let enabled: Vec<usize> = options
            .iter()
            .take(MAX_VISIBLE_ROWS)
            .enumerate()
            .filter_map(|(index, option)| (!option.disabled).then_some(index))
            .collect();
        if enabled.is_empty() {
            return EventPropagation::Continue;
        }
        let current_position = enabled
            .iter()
            .position(|index| *index == current_index)
            .unwrap_or(0) as isize;
        let next = (current_position + delta).rem_euclid(enabled.len() as isize) as usize;
        self.hovered_target = Some(CascaderTarget::Option {
            level,
            index: enabled[next],
        });
        EventPropagation::Stop
    }

    pub(super) fn move_column(&mut self, delta: isize) -> EventPropagation {
        if !self.is_open {
            return EventPropagation::Continue;
        }
        let Some((level, index)) = self.hovered_option() else {
            return EventPropagation::Continue;
        };
        if delta > 0 {
            let path = self.option_path_for(level, index);
            let Some(option) = self.option_at_path(&path[..path.len().saturating_sub(1)], index)
            else {
                return EventPropagation::Continue;
            };
            if option
                .children
                .as_ref()
                .is_some_and(|children| !children.is_empty())
            {
                self.active_path.truncate(level);
                self.active_path.push(index);
                if let Some(child_index) = self.first_enabled_in_level(level + 1) {
                    self.hovered_target = Some(CascaderTarget::Option {
                        level: level + 1,
                        index: child_index,
                    });
                    return EventPropagation::Stop;
                }
            }
            return EventPropagation::Continue;
        }

        if level == 0 {
            return EventPropagation::Continue;
        }
        let parent_index = self.active_path.get(level - 1).copied().unwrap_or(0);
        self.active_path.truncate(level - 1);
        self.hovered_target = Some(CascaderTarget::Option {
            level: level - 1,
            index: parent_index,
        });
        EventPropagation::Stop
    }

    pub(super) fn set_hover_edge(&mut self, end: bool) -> EventPropagation {
        if !self.is_open {
            return EventPropagation::Continue;
        }
        let level = self.hovered_option().map(|(level, _)| level).unwrap_or(0);
        let parent_path = self.column_paths().get(level).cloned().unwrap_or_default();
        let Some(options) = self.options_at_path(&parent_path) else {
            return EventPropagation::Continue;
        };
        let range: Box<dyn Iterator<Item = usize>> = if end {
            Box::new((0..options.len().min(MAX_VISIBLE_ROWS)).rev())
        } else {
            Box::new(0..options.len().min(MAX_VISIBLE_ROWS))
        };
        for index in range {
            if !options[index].disabled {
                self.hovered_target = Some(CascaderTarget::Option { level, index });
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Continue
    }
}
