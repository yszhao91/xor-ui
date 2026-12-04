//! 数值输入包装，独立于密码和搜索呈现。
use super::super::*;
// 数字输入

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputNumber {
    pub input: Input,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    pub precision: Option<usize>,
}

impl Default for InputNumber {
    fn default() -> Self {
        Self::new()
    }
}

impl InputNumber {
    pub fn new() -> Self {
        let mut config = InputConfig::new();
        config.input_type = InputType::Number;
        Self {
            input: Input::new(config),
            min: None,
            max: None,
            step: 1.0,
            precision: None,
        }
    }

    pub fn with_value(value: f64) -> Self {
        let mut num = Self::new();
        num.set_value(value);
        num
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = Some(precision);
        self
    }

    pub fn value(&self) -> Option<f64> {
        self.input.config.value.parse().ok()
    }

    pub fn set_value(&mut self, value: f64) {
        let clamped = self.clamp(value);
        let formatted = if let Some(p) = self.precision {
            format!("{:.1$}", clamped, p)
        } else {
            format!("{}", clamped)
        };
        self.input.set_value(formatted);
    }

    fn clamp(&self, value: f64) -> f64 {
        let mut v = value;
        if let Some(min) = self.min {
            v = v.max(min);
        }
        if let Some(max) = self.max {
            v = v.min(max);
        }
        v
    }

    pub fn increase(&mut self) {
        if let Some(v) = self.value() {
            self.set_value(v + self.step);
        }
    }

    pub fn decrease(&mut self) {
        if let Some(v) = self.value() {
            self.set_value(v - self.step);
        }
    }
}

impl Component for InputNumber {
    fn text_edit_state(&self) -> Option<crate::core::TextEditState> {
        self.input.text_edit_state()
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        self.input.visit_children_mut(visitor);
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        self.input.focus_registration()
    }

    fn transform(&self) -> &ComponentTransform {
        self.input.transform()
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        self.input.transform_mut()
    }

    fn layout_props(&self) -> &LayoutProps {
        self.input.layout_props()
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        self.input.layout_props_mut()
    }

    fn local_bounds(&self) -> Rect {
        self.input.local_bounds()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        Component::render_content(&mut self.input, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        Component::handle_event(&mut self.input, ctx, event)
    }
}
