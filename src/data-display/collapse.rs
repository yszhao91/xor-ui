//! Collapse data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use std::collections::HashSet;

const DEFAULT_WIDTH: f32 = 360.0;
const HEADER_HEIGHT: f32 = 44.0;
const CONTENT_HEIGHT: f32 = 64.0;
const ICON_SIZE: f32 = 16.0;

#[derive(Debug, Clone)]
pub struct CollapseConfig {
    pub accordion: bool,
    pub bordered: bool,
}

impl Default for CollapseConfig {
    fn default() -> Self {
        Self {
            accordion: false,
            bordered: true,
        }
    }
}

impl CollapseConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Collapse {
    pub config: CollapseConfig,
    pub panels: Vec<CollapsePanel>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
    active_keys: HashSet<String>,
    hovered_key: Option<String>,
}

impl Default for Collapse {
    fn default() -> Self {
        Self::new(CollapseConfig::default())
    }
}

impl Collapse {
    pub fn new(config: CollapseConfig) -> Self {
        Self {
            config,
            panels: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
            active_keys: HashSet::new(),
            hovered_key: None,
        }
    }

    pub fn panels(mut self, panels: impl IntoIterator<Item = CollapsePanel>) -> Self {
        self.panels = panels.into_iter().collect();
        self
    }

    pub fn panel(mut self, panel: CollapsePanel) -> Self {
        self.panels.push(panel);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn active_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.active_keys = keys.into_iter().map(Into::into).collect();
        if self.config.accordion
            && self.active_keys.len() > 1
            && let Some(first) = self.active_keys.iter().next().cloned()
        {
            self.active_keys.clear();
            self.active_keys.insert(first);
        }
        self
    }

    pub fn is_active(&self, key: &str) -> bool {
        self.active_keys.contains(key)
    }

    pub fn active_key(&self) -> Option<&str> {
        self.active_keys.iter().next().map(String::as_str)
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.hovered_key.as_deref()
    }

    pub fn toggle(&mut self, key: &str) {
        let Some(panel) = self.panels.iter().find(|panel| panel.key == key) else {
            return;
        };
        if panel.disabled {
            return;
        }

        if self.active_keys.contains(key) {
            self.active_keys.remove(key);
        } else {
            if self.config.accordion {
                self.active_keys.clear();
            }
            self.active_keys.insert(key.to_string());
        }
    }

    fn total_height(&self) -> f32 {
        self.panels.iter().fold(0.0, |height, panel| {
            height
                + HEADER_HEIGHT
                + if self.active_keys.contains(&panel.key) {
                    CONTENT_HEIGHT
                } else {
                    0.0
                }
        })
    }

    fn header_at(&self, point: Point) -> Option<usize> {
        if point.x < 0.0 || point.x > self.width || point.y < 0.0 {
            return None;
        }

        let mut y = 0.0;
        for (index, panel) in self.panels.iter().enumerate() {
            let header = Rect::new(0.0, y, self.width, HEADER_HEIGHT);
            if header.contains(point) {
                return Some(index);
            }
            y += HEADER_HEIGHT;
            if self.active_keys.contains(&panel.key) {
                y += CONTENT_HEIGHT;
            }
        }
        None
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }
}

#[derive(Debug, Clone)]
pub struct CollapsePanel {
    pub key: String,
    pub header: String,
    pub disabled: bool,
    pub content: Option<String>,
}

impl CollapsePanel {
    pub fn new(key: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            disabled: false,
            content: None,
        }
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[cfg(test)]
mod tests;

#[path = "collapse/component_contract.rs"]
mod component_contract;
