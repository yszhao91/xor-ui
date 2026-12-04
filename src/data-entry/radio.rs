//! Ant Design style radio components.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{Point, PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const RADIO_SIZE: f32 = 16.0;
const LABEL_GAP: f32 = 8.0;
const FONT_SIZE: f32 = 14.0;
const ROW_HEIGHT: f32 = 24.0;
const HORIZONTAL_GAP: f32 = 24.0;
const VERTICAL_GAP: f32 = 8.0;
const RADIO_BUTTON_HEIGHT: f32 = 32.0;
const RADIO_BUTTON_MIN_WIDTH: f32 = 64.0;
const RADIO_BUTTON_PADDING_X: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RadioState {
    #[default]
    Normal,
    Hover,
    Active,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Radio {
    pub config: RadioConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip)]
    pub state: RadioState,
    pub hovered: bool,
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
}

impl Default for Radio {
    fn default() -> Self {
        Self::new(RadioConfig::default())
    }
}

impl Radio {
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
        self.size = (width.max(RADIO_SIZE), height.max(RADIO_SIZE));
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.set_checked(checked);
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

    pub fn is_checked(&self) -> bool {
        self.config.checked
    }

    pub fn is_disabled(&self) -> bool {
        self.config.disabled
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.config.checked = checked;
    }

    fn measure_size(label: &str) -> (f32, f32) {
        let label_width = if label.is_empty() {
            0.0
        } else {
            LABEL_GAP + estimate_text_width(label, FONT_SIZE)
        };
        (RADIO_SIZE + label_width, ROW_HEIGHT)
    }

    fn radio_rect(&self) -> Rect {
        Rect::new(
            0.0,
            (self.size.1 - RADIO_SIZE) / 2.0,
            RADIO_SIZE,
            RADIO_SIZE,
        )
    }

    fn full_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioGroup {
    pub options: Vec<RadioOption>,
    pub value: String,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub direction: RadioGroupDirection,
    pub gap: f32,
    pub disabled: bool,
    pub option_type: RadioGroupOptionType,
    pub button_style: RadioButtonStyle,
    #[serde(skip)]
    hovered_index: Option<usize>,
    #[serde(skip)]
    pressed_index: Option<usize>,
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self {
            options: Vec::new(),
            value: String::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
            direction: RadioGroupDirection::Vertical,
            gap: VERTICAL_GAP,
            disabled: false,
            option_type: RadioGroupOptionType::Default,
            button_style: RadioButtonStyle::Solid,
            hovered_index: None,
            pressed_index: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioButton {
    pub config: RadioConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip)]
    pub state: RadioState,
    pub hovered: bool,
    pub button_style: RadioButtonStyle,
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
}

fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            if ch.is_ascii() {
                font_size * 0.55
            } else {
                font_size
            }
        })
        .sum()
}

#[cfg(test)]
mod tests;

#[path = "radio/options.rs"]
mod options;
pub use options::RadioButtonStyle;
pub use options::RadioConfig;
pub use options::RadioGroupDirection;
pub use options::RadioGroupOptionType;
pub use options::RadioOption;

#[path = "radio/button_configuration.rs"]
mod button_configuration;
#[path = "radio/button_painting.rs"]
mod button_painting;
#[path = "radio/group_geometry.rs"]
mod group_geometry;
#[path = "radio/group_painting.rs"]
mod group_painting;
#[path = "radio/radio_painting.rs"]
mod radio_painting;

#[path = "radio/component_contract.rs"]
mod component_contract;

#[path = "radio/group_configuration.rs"]
mod group_configuration;
