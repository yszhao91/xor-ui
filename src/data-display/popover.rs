//! Popover and Popconfirm data display components.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{
    BlurEvent, EventCtx, FocusEvent, KeyCode, OverlayController, OverlayTransition, Point,
    PointerButton, PointerPhase, Rect, RenderLayer, SemanticIcon, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_TRIGGER_WIDTH: f32 = 128.0;
const DEFAULT_TRIGGER_HEIGHT: f32 = 32.0;
const DEFAULT_POPUP_WIDTH: f32 = 248.0;
const MIN_POPUP_HEIGHT: f32 = 72.0;
const TITLE_HEIGHT: f32 = 30.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 12.0;
const POPUP_GAP: f32 = 8.0;
const ARROW_SIZE: f32 = 8.0;
const BUTTON_HEIGHT: f32 = 28.0;
const BUTTON_GAP: f32 = 8.0;

#[derive(Debug, Clone)]
pub struct PopoverConfig {
    pub title: Option<String>,
    pub content: String,
    pub placement: PopoverPlacement,
    pub trigger: PopoverTrigger,
}

impl Default for PopoverConfig {
    fn default() -> Self {
        Self {
            title: None,
            content: String::new(),
            placement: PopoverPlacement::Top,
            trigger: PopoverTrigger::Hover,
        }
    }
}

impl PopoverConfig {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn trigger(mut self, trigger: PopoverTrigger) -> Self {
        self.trigger = trigger;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PopoverTrigger {
    Hover,
    Focus,
    Click,
    ContextMenu,
}

#[derive(Debug, Clone)]
pub struct Popover {
    pub config: PopoverConfig,
    pub label: String,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub popup_width: f32,
    pub id: String,
    open: bool,
    trigger_hovered: bool,
    trigger_pressed: bool,
    overlay: OverlayController,
}

impl Default for Popover {
    fn default() -> Self {
        Self::new("Popover", PopoverConfig::default())
    }
}

impl Popover {
    pub fn new(label: impl Into<String>, config: PopoverConfig) -> Self {
        Self {
            config,
            label: label.into(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_TRIGGER_WIDTH, DEFAULT_TRIGGER_HEIGHT),
            popup_width: DEFAULT_POPUP_WIDTH,
            id: String::new(),
            open: false,
            trigger_hovered: false,
            trigger_pressed: false,
            overlay: OverlayController::new(),
        }
    }

    pub fn simple(label: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new(label, PopoverConfig::new(content))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(24.0), height.max(20.0));
        self
    }

    pub fn popup_width(mut self, width: f32) -> Self {
        self.popup_width = width.max(160.0);
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.title = Some(title.into());
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.config.content = content.into();
        self
    }

    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.config.placement = placement;
        self
    }

    pub fn trigger(mut self, trigger: PopoverTrigger) -> Self {
        self.config.trigger = trigger;
        self
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open && self.has_popup_content();
        self.trigger_pressed = self.open;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    fn has_popup_content(&self) -> bool {
        self.config
            .title
            .as_ref()
            .is_some_and(|title| !title.is_empty())
            || !self.config.content.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct Popconfirm {
    pub title: String,
    pub ok_text: String,
    pub cancel_text: String,
    pub placement: PopconfirmPlacement,
    pub label: String,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    open: bool,
    trigger_hovered: bool,
    trigger_pressed: bool,
    last_action: Option<PopconfirmAction>,
    overlay: OverlayController,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopconfirmAction {
    Ok,
    Cancel,
}

impl Default for Popconfirm {
    fn default() -> Self {
        Self::new("Delete", "Are you sure?")
    }
}

impl Popconfirm {
    pub fn new(label: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ok_text: "OK".to_string(),
            cancel_text: "Cancel".to_string(),
            placement: PopconfirmPlacement::Top,
            label: label.into(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_TRIGGER_WIDTH, DEFAULT_TRIGGER_HEIGHT),
            open: false,
            trigger_hovered: false,
            trigger_pressed: false,
            last_action: None,
            overlay: OverlayController::new(),
        }
    }

    pub fn texts(mut self, ok_text: impl Into<String>, cancel_text: impl Into<String>) -> Self {
        self.ok_text = ok_text.into();
        self.cancel_text = cancel_text.into();
        self
    }

    pub fn placement(mut self, placement: PopconfirmPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(24.0), height.max(20.0));
        self
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open && self.has_popup_content();
        self.trigger_pressed = self.open;
    }

    pub fn last_action(&self) -> Option<PopconfirmAction> {
        self.last_action
    }

    pub fn take_action(&mut self) -> Option<PopconfirmAction> {
        self.last_action.take()
    }
}

#[cfg(test)]
mod tests;

#[path = "popover/positioning.rs"]
mod positioning;
pub use positioning::PopconfirmPlacement;
pub use positioning::PopoverPlacement;
use positioning::arrow_rect_for;
use positioning::popup_rect_for;
use positioning::union_rect;

#[path = "popover/confirmation_geometry.rs"]
mod confirmation_geometry;
#[path = "popover/confirmation_interaction.rs"]
mod confirmation_interaction;
#[path = "popover/confirmation_painting.rs"]
mod confirmation_painting;
#[path = "popover/popover_interaction.rs"]
mod popover_interaction;
#[path = "popover/popover_painting.rs"]
mod popover_painting;

#[path = "popover/component_contract.rs"]
mod component_contract;

#[path = "popover/popover_geometry.rs"]
mod popover_geometry;
