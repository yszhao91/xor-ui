//! group_geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl RadioGroup {
    pub(super) fn option_is_disabled(&self, index: usize) -> bool {
        self.disabled
            || self
                .options
                .get(index)
                .is_some_and(|option| option.disabled)
    }

    pub(super) fn option_size(&self, option: &RadioOption) -> (f32, f32) {
        match self.option_type {
            RadioGroupOptionType::Default => Radio::measure_size(&option.label),
            RadioGroupOptionType::Button => RadioButton::measure_size(&option.label),
        }
    }

    pub(super) fn measure_size(&self) -> (f32, f32) {
        if self.options.is_empty() {
            return (0.0, 0.0);
        }

        match self.direction {
            RadioGroupDirection::Horizontal => {
                let mut width = 0.0;
                let mut height = 0.0_f32;
                for (index, option) in self.options.iter().enumerate() {
                    let (option_width, option_height) = self.option_size(option);
                    width += option_width;
                    height = height.max(option_height);
                    if index + 1 < self.options.len() {
                        width += self.gap;
                    }
                }
                (width, height)
            }
            RadioGroupDirection::Vertical => {
                let width = self
                    .options
                    .iter()
                    .map(|option| self.option_size(option).0)
                    .fold(0.0, f32::max);
                let height = self
                    .options
                    .iter()
                    .map(|option| self.option_size(option).1)
                    .sum::<f32>()
                    + self.gap * self.options.len().saturating_sub(1) as f32;
                (width, height)
            }
        }
    }

    pub(super) fn option_rects(&self) -> Vec<Rect> {
        let mut x = 0.0;
        let mut y = 0.0;

        self.options
            .iter()
            .map(|option| {
                let (width, height) = self.option_size(option);
                let rect = Rect::new(x, y, width, height);
                match self.direction {
                    RadioGroupDirection::Horizontal => x += width + self.gap,
                    RadioGroupDirection::Vertical => y += height + self.gap,
                }
                rect
            })
            .collect()
    }

    pub(super) fn option_index_at_event_point(&self, event: &UiEvent) -> Option<usize> {
        let local = self.transform.event_point_to_local(event)?;
        self.option_rects()
            .into_iter()
            .enumerate()
            .find(|(index, rect)| rect.contains(local) && !self.option_is_disabled(*index))
            .map(|(index, _)| index)
    }
}
