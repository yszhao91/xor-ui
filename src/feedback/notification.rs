//! Notification feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{ControlEventOutcome, ControlInteraction};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 360.0;
const ICON_SIZE: f32 = 22.0;
const CLOSE_SIZE: f32 = 18.0;
const CLOSE_HIT_SIZE: f32 = 28.0;
const PADDING_X: f32 = 20.0;
const PADDING_Y: f32 = 18.0;

#[derive(Debug, Clone)]
pub struct NotificationConfig {
    pub message: String,
    pub description: Option<String>,
    pub notification_type: NotificationType,
    pub duration: f32,
    pub placement: NotificationPlacement,
    pub closable: bool,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            message: String::new(),
            description: None,
            notification_type: NotificationType::Info,
            duration: 4.5,
            placement: NotificationPlacement::TopRight,
            closable: true,
        }
    }
}

impl NotificationConfig {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn notification_type(mut self, notification_type: NotificationType) -> Self {
        self.notification_type = notification_type;
        self
    }

    pub fn duration(mut self, duration: f32) -> Self {
        self.duration = duration;
        self
    }

    pub fn placement(mut self, placement: NotificationPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationType {
    Success,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationPlacement {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationAction {
    None,
    Close,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub config: NotificationConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
    pub closed: bool,
    pub last_action: NotificationAction,
    close_interaction: ControlInteraction,
    hovered: bool,
    close_rect: Option<Rect>,
}

impl Default for Notification {
    fn default() -> Self {
        Self::new(NotificationConfig::default())
    }
}

impl Notification {
    pub fn new(config: NotificationConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
            closed: false,
            last_action: NotificationAction::None,
            close_interaction: ControlInteraction::new(),
            hovered: false,
            close_rect: None,
        }
    }

    pub fn success(message: impl Into<String>) -> Self {
        Self::new(NotificationConfig::new(message).notification_type(NotificationType::Success))
    }

    pub fn info(message: impl Into<String>) -> Self {
        Self::new(NotificationConfig::new(message).notification_type(NotificationType::Info))
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(NotificationConfig::new(message).notification_type(NotificationType::Warning))
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self::new(NotificationConfig::new(message).notification_type(NotificationType::Error))
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.config.description = Some(description.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn close(&mut self) {
        self.closed = true;
        self.last_action = NotificationAction::Close;
        self.close_interaction.reset_transient();
        self.hovered = false;
    }

    pub fn open(&mut self) {
        self.closed = false;
        self.last_action = NotificationAction::None;
    }

    pub fn visible(&self) -> bool {
        !self.closed
    }

    pub fn close_hovered(&self) -> bool {
        self.close_interaction.hovered
    }

    pub fn anchor_position(&self, viewport_width: f32, viewport_height: f32, margin: f32) -> Point {
        let bounds = self.local_bounds();
        match self.config.placement {
            NotificationPlacement::TopLeft => Point::new(margin, margin),
            NotificationPlacement::TopRight => {
                Point::new(viewport_width - bounds.width - margin, margin)
            }
            NotificationPlacement::BottomLeft => {
                Point::new(margin, viewport_height - bounds.height - margin)
            }
            NotificationPlacement::BottomRight => Point::new(
                viewport_width - bounds.width - margin,
                viewport_height - bounds.height - margin,
            ),
        }
    }

    fn height(&self) -> f32 {
        if self.config.description.is_some() {
            112.0
        } else {
            76.0
        }
    }

    fn status_icon(&self) -> SemanticIcon {
        match self.config.notification_type {
            NotificationType::Success => SemanticIcon::Success,
            NotificationType::Info => SemanticIcon::Info,
            NotificationType::Warning => SemanticIcon::Warning,
            NotificationType::Error => SemanticIcon::Failure,
        }
    }

    fn status_color(&self) -> [f32; 4] {
        let theme = current_theme();
        match self.config.notification_type {
            NotificationType::Success => theme.colors.success,
            NotificationType::Info => theme.colors.info,
            NotificationType::Warning => theme.colors.warning,
            NotificationType::Error => theme.colors.error,
        }
    }

    fn close_rect(&self) -> Rect {
        Rect::new(
            self.width - PADDING_X - CLOSE_HIT_SIZE / 2.0,
            PADDING_Y - 5.0,
            CLOSE_HIT_SIZE,
            CLOSE_HIT_SIZE,
        )
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }
}

#[cfg(test)]
mod tests;

#[path = "notification/component_contract.rs"]
mod component_contract;
