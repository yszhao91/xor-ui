//! Timeline data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 420.0;
const ITEM_HEIGHT: f32 = 56.0;
const PADDING_Y: f32 = 18.0;
const DOT_SIZE: f32 = 10.0;

#[derive(Debug, Clone)]
pub struct TimelineConfig {
    pub mode: TimelineMode,
    pub pending: bool,
}

impl Default for TimelineConfig {
    fn default() -> Self {
        Self {
            mode: TimelineMode::Left,
            pending: false,
        }
    }
}

impl TimelineConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(mut self, mode: TimelineMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimelineMode {
    Left,
    Alternate,
    Right,
}

#[derive(Debug, Clone)]
pub struct Timeline {
    pub config: TimelineConfig,
    pub items: Vec<TimelineItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new(TimelineConfig::default())
    }
}

impl Timeline {
    pub fn new(config: TimelineConfig) -> Self {
        Self {
            config,
            items: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn pending(mut self, pending: bool) -> Self {
        self.config.pending = pending;
        self
    }

    fn total_items(&self) -> usize {
        self.items.len() + usize::from(self.config.pending)
    }

    fn total_height(&self) -> f32 {
        let count = self.total_items().max(1);
        PADDING_Y * 2.0 + ITEM_HEIGHT * count as f32
    }

    fn axis_x(&self) -> f32 {
        match self.config.mode {
            TimelineMode::Left => 88.0,
            TimelineMode::Right => self.width - 88.0,
            TimelineMode::Alternate => self.width / 2.0,
        }
        .clamp(40.0, self.width - 40.0)
    }

    fn item_side(&self, index: usize) -> TimelineSide {
        match self.config.mode {
            TimelineMode::Left => TimelineSide::Right,
            TimelineMode::Right => TimelineSide::Left,
            TimelineMode::Alternate => {
                if index & 1 == 0 {
                    TimelineSide::Right
                } else {
                    TimelineSide::Left
                }
            }
        }
    }

    fn color_from_name(&self, color: Option<&str>) -> [f32; 4] {
        let theme = current_theme();
        match color.unwrap_or("blue") {
            "green" | "success" => theme.colors.success,
            "red" | "error" => theme.colors.error,
            "yellow" | "warning" => theme.colors.warning,
            "gray" | "default" => theme.colors.text_quaternary,
            _ => theme.colors.primary,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TimelineItem {
    pub label: Option<String>,
    pub color: Option<String>,
    pub content: Option<String>,
}

impl TimelineItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            color: None,
            content: None,
        }
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct TimelinePending {
    pub pending: bool,
    pub dot: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimelineSide {
    Left,
    Right,
}

#[cfg(test)]
mod tests;

#[path = "timeline/component_contract.rs"]
mod component_contract;
