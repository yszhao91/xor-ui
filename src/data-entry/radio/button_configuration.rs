//! button_configuration：复用原类型和状态，保留原执行顺序。
use super::*;

impl RadioButton {
    pub fn new(config: RadioConfig) -> Self {
        let size = Self::measure_size(&config.label);
        let state = if config.disabled {
            RadioState::Disabled
        } else {
            RadioState::Normal
        };

        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size,
            state,
            hovered: false,
            button_style: RadioButtonStyle::Solid,
            component_id: Uuid::new_v4(),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (
            width.max(RADIO_BUTTON_MIN_WIDTH),
            height.max(RADIO_BUTTON_HEIGHT),
        );
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.config.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self.state = if disabled {
            RadioState::Disabled
        } else {
            RadioState::Normal
        };
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.config.label = label.into();
        self.size = Self::measure_size(&self.config.label);
        self
    }

    pub fn button_style(mut self, button_style: RadioButtonStyle) -> Self {
        self.button_style = button_style;
        self
    }

    pub fn is_checked(&self) -> bool {
        self.config.checked
    }

    pub(super) fn measure_size(label: &str) -> (f32, f32) {
        let width = estimate_text_width(label, FONT_SIZE) + RADIO_BUTTON_PADDING_X * 2.0;
        (width.max(RADIO_BUTTON_MIN_WIDTH), RADIO_BUTTON_HEIGHT)
    }

    pub(super) fn full_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
}
