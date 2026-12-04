//! Ant Design style checkbox components.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{Point, PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const CHECKBOX_SIZE: f32 = 16.0;
const LABEL_GAP: f32 = 8.0;
const FONT_SIZE: f32 = 14.0;
const ROW_HEIGHT: f32 = 24.0;
const HORIZONTAL_GAP: f32 = 24.0;
const VERTICAL_GAP: f32 = 8.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CheckboxConfig {
    pub checked: bool,
    pub disabled: bool,
    pub indeterminate: bool,
    pub label: String,
}

impl CheckboxConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        if checked {
            self.indeterminate = false;
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        if indeterminate {
            self.checked = false;
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CheckboxState {
    #[default]
    Normal,
    Hover,
    Active,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkbox {
    pub config: CheckboxConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip)]
    pub state: CheckboxState,
    pub hovered: bool,
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
}

impl Default for Checkbox {
    fn default() -> Self {
        Self::new(CheckboxConfig::default())
    }
}

impl Checkbox {
    pub fn new(config: CheckboxConfig) -> Self {
        let size = Self::measure_size(&config.label);
        let state = if config.disabled {
            CheckboxState::Disabled
        } else {
            CheckboxState::Normal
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
        self.size = (width.max(CHECKBOX_SIZE), height.max(CHECKBOX_SIZE));
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.set_checked(checked);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self.state = if disabled {
            CheckboxState::Disabled
        } else {
            CheckboxState::Normal
        };
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.set_indeterminate(indeterminate);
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

    pub fn is_indeterminate(&self) -> bool {
        self.config.indeterminate
    }

    pub fn is_disabled(&self) -> bool {
        self.config.disabled
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.config.checked = checked;
        if checked {
            self.config.indeterminate = false;
        }
    }

    pub fn set_indeterminate(&mut self, indeterminate: bool) {
        self.config.indeterminate = indeterminate;
        if indeterminate {
            self.config.checked = false;
        }
    }

    pub fn toggle(&mut self) {
        if self.config.disabled {
            return;
        }
        if self.config.indeterminate {
            self.config.indeterminate = false;
            self.config.checked = true;
        } else {
            self.config.checked = !self.config.checked;
        }
    }

    fn measure_size(label: &str) -> (f32, f32) {
        let label_width = if label.is_empty() {
            0.0
        } else {
            LABEL_GAP + estimate_text_width(label, FONT_SIZE)
        };
        (CHECKBOX_SIZE + label_width, ROW_HEIGHT)
    }

    fn box_rect(&self) -> Rect {
        Rect::new(
            0.0,
            (self.size.1 - CHECKBOX_SIZE) / 2.0,
            CHECKBOX_SIZE,
            CHECKBOX_SIZE,
        )
    }

    fn full_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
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

#[path = "checkbox/group.rs"]
mod group;
pub use group::CheckboxGroup;
pub use group::CheckboxGroupDirection;
pub use group::CheckboxOption;

#[path = "checkbox/interaction.rs"]
mod interaction;
#[path = "checkbox/painting.rs"]
mod painting;

#[path = "checkbox/component_contract.rs"]
mod component_contract;
