//! Breadcrumb navigation component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 360.0;
const DEFAULT_HEIGHT: f32 = 40.0;
const PADDING_X: f32 = 10.0;
const PADDING_Y: f32 = 5.0;
const ITEM_HEIGHT: f32 = 30.0;
const ITEM_PADDING_X: f32 = 8.0;
const ITEM_GAP: f32 = 4.0;
const ICON_SIZE: f32 = 14.0;
const ICON_GAP: f32 = 6.0;
const SEPARATOR_WIDTH: f32 = 18.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbConfig {
    pub separator: String,
    pub show_background: bool,
    pub disabled: bool,
}

impl Default for BreadcrumbConfig {
    fn default() -> Self {
        Self {
            separator: "/".to_string(),
            show_background: true,
            disabled: false,
        }
    }
}

impl BreadcrumbConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = separator.into();
        self
    }

    pub fn chevron_separator(mut self) -> Self {
        self.separator = "chevron".to_string();
        self
    }

    pub fn show_background(mut self, show_background: bool) -> Self {
        self.show_background = show_background;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Breadcrumb {
    pub config: BreadcrumbConfig,
    pub items: Vec<BreadcrumbItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    hovered_index: Option<usize>,
    pressed_index: Option<usize>,
    selected_index: Option<usize>,
    clicked_index: Option<usize>,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    pub fn new() -> Self {
        Self::with_config(BreadcrumbConfig::default())
    }

    pub fn with_config(config: BreadcrumbConfig) -> Self {
        Self {
            config,
            items: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
            hovered_index: None,
            pressed_index: None,
            selected_index: None,
            clicked_index: None,
        }
    }

    pub fn with_items(items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        Self::new().items(items)
    }

    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items = items.into_iter().collect();
        self.selected_index = self.current_index();
        self
    }

    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self.selected_index = self.current_index();
        self
    }

    pub fn config(mut self, config: BreadcrumbConfig) -> Self {
        self.config = config;
        self
    }

    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.config.separator = separator.into();
        self
    }

    pub fn chevron_separator(mut self) -> Self {
        self.config.separator = "chevron".to_string();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(120.0), height.max(32.0));
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    pub fn clicked_index(&self) -> Option<usize> {
        self.clicked_index
    }

    pub fn take_clicked_index(&mut self) -> Option<usize> {
        self.clicked_index.take()
    }

    pub fn clicked_item(&self) -> Option<&BreadcrumbItem> {
        self.clicked_index.and_then(|index| self.items.get(index))
    }

    fn current_index(&self) -> Option<usize> {
        self.items.len().checked_sub(1)
    }
}

#[derive(Debug, Clone)]
struct BreadcrumbLayout {
    index: usize,
    item_rect: Rect,
    icon_rect: Option<Rect>,
    text_rect: Rect,
    separator_rect: Option<Rect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbItem {
    pub title: String,
    pub href: Option<String>,
    pub disabled: bool,
    pub icon: Option<SemanticIcon>,
}

impl BreadcrumbItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            href: None,
            disabled: false,
            icon: None,
        }
    }

    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbSeparator {
    pub separator: String,
}

impl BreadcrumbSeparator {
    pub fn new(separator: impl Into<String>) -> Self {
        Self {
            separator: separator.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbRouter {
    pub routes: Vec<String>,
}

impl BreadcrumbRouter {
    pub fn new(routes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            routes: routes.into_iter().map(Into::into).collect(),
        }
    }

    pub fn into_breadcrumb(self) -> Breadcrumb {
        Breadcrumb::with_items(
            self.routes
                .into_iter()
                .map(|route| BreadcrumbItem::new(route).href("#")),
        )
    }
}

#[cfg(test)]
mod tests;

#[path = "breadcrumb/geometry.rs"]
mod geometry;
#[path = "breadcrumb/interaction.rs"]
mod interaction;

#[path = "breadcrumb/component_contract.rs"]
mod component_contract;
