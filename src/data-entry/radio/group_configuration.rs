//! group_configuration：复用原类型和状态，保留原执行顺序。
use super::*;

impl RadioGroup {
    pub fn new(options: Vec<RadioOption>) -> Self {
        let mut group = Self {
            options,
            ..Default::default()
        };
        group.size = group.measure_size();
        group
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn direction(mut self, direction: RadioGroupDirection) -> Self {
        self.direction = direction;
        if matches!(self.option_type, RadioGroupOptionType::Default) {
            self.gap = match direction {
                RadioGroupDirection::Horizontal => HORIZONTAL_GAP,
                RadioGroupDirection::Vertical => VERTICAL_GAP,
            };
        }
        self.size = self.measure_size();
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self.size = self.measure_size();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(0.0), height.max(0.0));
        self
    }

    pub fn options(mut self, options: Vec<RadioOption>) -> Self {
        self.options = options;
        self.size = self.measure_size();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn option_type(mut self, option_type: RadioGroupOptionType) -> Self {
        self.option_type = option_type;
        if matches!(option_type, RadioGroupOptionType::Button) {
            self.direction = RadioGroupDirection::Horizontal;
            self.gap = 0.0;
        }
        self.size = self.measure_size();
        self
    }

    pub fn button_style(mut self, button_style: RadioButtonStyle) -> Self {
        self.button_style = button_style;
        self
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }

    pub fn selected_value(&self) -> Option<&str> {
        if self.value.is_empty() {
            None
        } else {
            Some(self.value.as_str())
        }
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
    }

    pub fn clear_value(&mut self) {
        self.value.clear();
    }
}
