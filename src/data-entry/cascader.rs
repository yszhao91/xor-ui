//! Cascader data-entry component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{
    EventCtx, KeyCode, OverlayController, OverlayTransition, Point, PointerPhase, Rect,
    RenderLayer, SemanticIcon, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 220.0;
const CONTROL_HEIGHT: f32 = 32.0;
const DROPDOWN_GAP: f32 = 4.0;
const COLUMN_WIDTH: f32 = 184.0;
const OPTION_HEIGHT: f32 = 32.0;
const MAX_VISIBLE_ROWS: usize = 8;
const PADDING_X: f32 = 12.0;
const ICON_SIZE: f32 = 14.0;
const CLEAR_SIZE: f32 = 16.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascaderConfig {
    pub options: Vec<CascaderOption>,
    pub placeholder: String,
    pub disabled: bool,
    pub allow_clear: bool,
    pub change_on_select: bool,
}

impl Default for CascaderConfig {
    fn default() -> Self {
        Self {
            options: Vec::new(),
            placeholder: "Please select".to_string(),
            disabled: false,
            allow_clear: false,
            change_on_select: false,
        }
    }
}

impl CascaderConfig {
    pub fn new(options: impl IntoIterator<Item = CascaderOption>) -> Self {
        Self {
            options: options.into_iter().collect(),
            ..Self::default()
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        self
    }

    pub fn change_on_select(mut self, change_on_select: bool) -> Self {
        self.change_on_select = change_on_select;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascaderOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub children: Option<Vec<CascaderOption>>,
}

impl CascaderOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            children: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = CascaderOption>) -> Self {
        self.children = Some(children.into_iter().collect());
        self
    }

    pub fn is_leaf(&self) -> bool {
        self.children.as_ref().is_none_or(Vec::is_empty)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CascaderState {
    #[default]
    Normal,
    Hover,
    Focus,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CascaderTarget {
    Control,
    Clear,
    Option { level: usize, index: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cascader {
    pub config: CascaderConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub is_open: bool,
    #[serde(skip)]
    pub state: CascaderState,
    pub active_path: Vec<usize>,
    pub selected_path: Vec<usize>,
    #[serde(skip)]
    hovered_target: Option<CascaderTarget>,
    #[serde(skip)]
    pressed_target: Option<CascaderTarget>,
    #[serde(skip)]
    changed_values: Option<Vec<String>>,
    #[serde(skip)]
    overlay: OverlayController,
}

impl Default for Cascader {
    fn default() -> Self {
        Self::with_config(CascaderConfig::default())
    }
}

impl Cascader {
    pub fn new(options: impl IntoIterator<Item = CascaderOption>) -> Self {
        Self::with_config(CascaderConfig::new(options))
    }

    pub fn with_config(config: CascaderConfig) -> Self {
        let state = if config.disabled {
            CascaderState::Disabled
        } else {
            CascaderState::Normal
        };
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, CONTROL_HEIGHT),
            is_open: false,
            state,
            active_path: Vec::new(),
            selected_path: Vec::new(),
            hovered_target: None,
            pressed_target: None,
            changed_values: None,
            overlay: OverlayController::new(),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(120.0), height.max(28.0));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.config.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self.state = if disabled {
            self.is_open = false;
            CascaderState::Disabled
        } else {
            CascaderState::Normal
        };
        self
    }

    pub fn allow_clear(mut self, allow_clear: bool) -> Self {
        self.config.allow_clear = allow_clear;
        self
    }

    pub fn change_on_select(mut self, change_on_select: bool) -> Self {
        self.config.change_on_select = change_on_select;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.is_open = open && !self.config.disabled;
        if self.is_open {
            self.state = CascaderState::Focus;
            self.sync_active_path_from_selection();
        }
        self
    }

    pub fn values(&self) -> Vec<String> {
        self.values_for_path(&self.selected_path)
    }

    pub fn labels(&self) -> Vec<String> {
        self.labels_for_path(&self.selected_path)
    }

    pub fn display_text(&self) -> String {
        let labels = self.labels();
        if labels.is_empty() {
            self.config.placeholder.clone()
        } else {
            labels.join(" / ")
        }
    }

    pub fn changed_values(&self) -> Option<&[String]> {
        self.changed_values.as_deref()
    }

    pub fn take_changed_values(&mut self) -> Option<Vec<String>> {
        self.changed_values.take()
    }

    pub fn hovered_option(&self) -> Option<(usize, usize)> {
        match self.hovered_target {
            Some(CascaderTarget::Option { level, index }) => Some((level, index)),
            _ => None,
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_path.clear();
        self.active_path.clear();
        self.hovered_target = None;
        self.changed_values = Some(Vec::new());
    }
}

#[cfg(test)]
mod tests;

#[path = "cascader/geometry.rs"]
mod geometry;
#[path = "cascader/navigation.rs"]
mod navigation;
#[path = "cascader/painting.rs"]
mod painting;
#[path = "cascader/paths.rs"]
mod paths;
#[path = "cascader/popup.rs"]
mod popup;

#[path = "cascader/component_contract.rs"]
mod component_contract;
