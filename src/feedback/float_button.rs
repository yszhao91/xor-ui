//! FloatButton feedback/action component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{ControlEventOutcome, ControlInteraction};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::current_theme;
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_SIZE: f32 = 40.0;
const ICON_SIZE: f32 = 18.0;

#[derive(Debug, Clone)]
pub struct FloatButtonConfig {
    pub button_type: FloatButtonType,
    pub shape: FloatButtonShape,
    pub icon: SemanticIcon,
    pub disabled: bool,
    pub loading: bool,
}

impl Default for FloatButtonConfig {
    fn default() -> Self {
        Self {
            button_type: FloatButtonType::Default,
            shape: FloatButtonShape::Circle,
            icon: SemanticIcon::Plus,
            disabled: false,
            loading: false,
        }
    }
}

impl FloatButtonConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button_type(mut self, button_type: FloatButtonType) -> Self {
        self.button_type = button_type;
        self
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = icon;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloatButtonType {
    Default,
    Primary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloatButtonShape {
    Circle,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatButtonAction {
    None,
    Click,
}

#[derive(Debug, Clone)]
pub struct FloatButton {
    pub config: FloatButtonConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: f32,
    pub last_action: FloatButtonAction,
    interaction: ControlInteraction,
}

impl Default for FloatButton {
    fn default() -> Self {
        Self::new(FloatButtonConfig::default())
    }
}

impl FloatButton {
    pub fn new(config: FloatButtonConfig) -> Self {
        let mut interaction = ControlInteraction::new();
        interaction.set_disabled(config.disabled || config.loading);
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: DEFAULT_SIZE,
            last_action: FloatButtonAction::None,
            interaction,
        }
    }

    pub fn primary(icon: SemanticIcon) -> Self {
        Self::new(
            FloatButtonConfig::new()
                .button_type(FloatButtonType::Primary)
                .icon(icon),
        )
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.config.icon = icon;
        self
    }

    pub fn button_type(mut self, button_type: FloatButtonType) -> Self {
        self.config.button_type = button_type;
        self
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.config.shape = shape;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self.sync_disabled();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self.sync_disabled();
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn clicked(&self) -> bool {
        self.last_action == FloatButtonAction::Click
    }

    pub fn hovered(&self) -> bool {
        self.interaction.hovered
    }

    pub fn pressed(&self) -> bool {
        self.interaction.pressed
    }

    fn sync_disabled(&mut self) {
        self.interaction
            .set_disabled(self.config.disabled || self.config.loading);
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }

    fn colors(&self) -> ([f32; 4], [f32; 4], [f32; 4]) {
        let theme = current_theme();
        if self.config.disabled || self.config.loading {
            return (
                theme.colors.component,
                theme.colors.component,
                theme.colors.text_disabled,
            );
        }

        match self.config.button_type {
            FloatButtonType::Primary => {
                let bg = if self.interaction.pressed {
                    theme.colors.primary_active
                } else if self.interaction.hovered {
                    theme.colors.primary_hover
                } else {
                    theme.colors.primary
                };
                (
                    bg,
                    theme.colors.primary_outline,
                    theme.colors.text_on_primary,
                )
            }
            FloatButtonType::Default => {
                let bg = if self.interaction.pressed {
                    theme.colors.component_active
                } else if self.interaction.hovered {
                    theme.colors.component_hover
                } else {
                    theme.colors.bg_container
                };
                (bg, theme.colors.border, theme.colors.text_primary)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackTop {
    pub visibility_height: f32,
}

#[cfg(test)]
mod tests;

#[path = "float_button/component_contract.rs"]
mod component_contract;
