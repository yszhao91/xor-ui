//! 原所有者的builder职责；复用同一模型和执行合同。
use super::*;

#[derive(Default)]
pub struct SliderBuilder {
    pub(super) min: f64,
    pub(super) max: f64,
    pub(super) step: Option<f64>,
    pub(super) disabled: bool,
    pub(super) marks: HashMap<i32, String>,
    pub(super) default_value: Option<f64>,
    pub(super) default_range: Option<(f64, f64)>,
}

impl SliderBuilder {
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn marks(mut self, marks: HashMap<i32, String>) -> Self {
        self.marks = marks;
        self
    }

    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn default_range(mut self, range: (f64, f64)) -> Self {
        self.default_range = Some(range);
        self
    }

    pub fn build(self) -> Slider {
        let mut slider = if let Some(range) = self.default_range {
            Slider::new_range(range)
        } else {
            Slider::new(self.default_value.unwrap_or(0.0))
        };

        slider.config.min = self.min;
        slider.config.max = self.max;
        slider.config.step = self.step;
        slider.config.disabled = self.disabled;
        slider.config.marks = self.marks;

        slider.clamp_values();
        slider
    }
}
