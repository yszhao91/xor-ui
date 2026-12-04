//! 原所有者的group职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckboxOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub checked: bool,
}

impl CheckboxOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            checked: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckboxGroupDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckboxGroup {
    pub options: Vec<CheckboxOption>,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub direction: CheckboxGroupDirection,
    pub gap: f32,
}

impl Default for CheckboxGroup {
    fn default() -> Self {
        Self {
            options: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (200.0, ROW_HEIGHT),
            direction: CheckboxGroupDirection::Vertical,
            gap: VERTICAL_GAP,
        }
    }
}

impl CheckboxGroup {
    pub fn new(options: Vec<CheckboxOption>) -> Self {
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

    pub fn direction(mut self, direction: CheckboxGroupDirection) -> Self {
        self.direction = direction;
        self.gap = match direction {
            CheckboxGroupDirection::Horizontal => HORIZONTAL_GAP,
            CheckboxGroupDirection::Vertical => VERTICAL_GAP,
        };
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

    pub fn options(mut self, options: Vec<CheckboxOption>) -> Self {
        self.options = options;
        self.size = self.measure_size();
        self
    }

    pub fn get_checked_values(&self) -> Vec<String> {
        self.options
            .iter()
            .filter(|option| option.checked)
            .map(|option| option.value.clone())
            .collect()
    }

    pub fn set_checked_values<I, S>(&mut self, values: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let values = values
            .into_iter()
            .map(|value| value.as_ref().to_string())
            .collect::<Vec<_>>();
        for option in &mut self.options {
            if !option.disabled {
                option.checked = values.iter().any(|value| value == &option.value);
            }
        }
    }

    pub fn check_all(&mut self, checked: bool) {
        for option in &mut self.options {
            if !option.disabled {
                option.checked = checked;
            }
        }
    }

    pub fn all_checked(&self) -> bool {
        self.options
            .iter()
            .filter(|option| !option.disabled)
            .all(|option| option.checked)
    }

    pub fn any_checked(&self) -> bool {
        self.options
            .iter()
            .filter(|option| !option.disabled)
            .any(|option| option.checked)
    }

    pub fn is_indeterminate(&self) -> bool {
        self.any_checked() && !self.all_checked()
    }

    pub(super) fn measure_size(&self) -> (f32, f32) {
        if self.options.is_empty() {
            return (0.0, 0.0);
        }

        match self.direction {
            CheckboxGroupDirection::Horizontal => {
                let width = self
                    .options
                    .iter()
                    .enumerate()
                    .map(|(index, option)| {
                        let option_width = Checkbox::measure_size(&option.label).0;
                        if index == 0 {
                            option_width
                        } else {
                            option_width + self.gap
                        }
                    })
                    .sum::<f32>();
                (width, ROW_HEIGHT)
            }
            CheckboxGroupDirection::Vertical => {
                let width = self
                    .options
                    .iter()
                    .map(|option| Checkbox::measure_size(&option.label).0)
                    .fold(0.0, f32::max);
                let height = ROW_HEIGHT * self.options.len() as f32
                    + self.gap * (self.options.len() - 1) as f32;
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
                let (width, height) = Checkbox::measure_size(&option.label);
                let rect = Rect::new(x, y, width, height);
                match self.direction {
                    CheckboxGroupDirection::Horizontal => x += width + self.gap,
                    CheckboxGroupDirection::Vertical => y += height + self.gap,
                }
                rect
            })
            .collect()
    }

    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        for (option, rect) in self.options.iter().zip(self.option_rects()) {
            let mut checkbox = Checkbox::new(
                CheckboxConfig::new()
                    .label(option.label.clone())
                    .checked(option.checked)
                    .disabled(option.disabled),
            )
            .position(rect.x, rect.y);
            Component::render(&mut checkbox, ctx);
        }
    }

    pub(super) fn handle_group_event(&mut self, event: &UiEvent) -> bool {
        for (index, rect) in self.option_rects().into_iter().enumerate() {
            let option = &self.options[index];
            let mut checkbox = Checkbox::new(
                CheckboxConfig::new()
                    .label(option.label.clone())
                    .checked(option.checked)
                    .disabled(option.disabled),
            )
            .position(rect.x, rect.y);
            checkbox.update_transform(&self.transform.world_transform);

            if checkbox.handle_checkbox_event(event) {
                if !self.options[index].disabled {
                    self.options[index].checked = checkbox.is_checked();
                }
                return true;
            }
        }

        false
    }
}

impl Component for CheckboxGroup {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.size = self.measure_size();
        self.render_local_content(ctx);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.handle_group_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
