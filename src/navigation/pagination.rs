//! Pagination navigation component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const BUTTON_SIZE: f32 = 30.0;
const BUTTON_GAP: f32 = 6.0;
const ELLIPSIS_WIDTH: f32 = 24.0;
const TOTAL_WIDTH: f32 = 96.0;
const SIZE_BUTTON_WIDTH: f32 = 58.0;
const DEFAULT_HEIGHT: f32 = 32.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationConfig {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
    pub show_size_changer: bool,
    pub show_total: bool,
}

impl Default for PaginationConfig {
    fn default() -> Self {
        Self {
            current: 1,
            page_size: 10,
            total: 0,
            show_size_changer: false,
            show_total: false,
        }
    }
}

impl PaginationConfig {
    pub fn new(total: usize) -> Self {
        Self {
            total,
            ..Self::default()
        }
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = current.max(1);
        self
    }

    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.show_size_changer = show;
        self
    }

    pub fn show_total(mut self, show: bool) -> Self {
        self.show_total = show;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Pagination {
    pub config: PaginationConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub page_size_options: Vec<usize>,
    hovered_target: Option<PaginationTarget>,
    pressed_target: Option<PaginationTarget>,
    clicked_page: Option<usize>,
    changed_page_size: Option<usize>,
}

impl Default for Pagination {
    fn default() -> Self {
        Self::new(PaginationConfig::default())
    }
}

impl Pagination {
    pub fn new(config: PaginationConfig) -> Self {
        let mut pagination = Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            page_size_options: vec![10, 20, 50],
            hovered_target: None,
            pressed_target: None,
            clicked_page: None,
            changed_page_size: None,
        };
        pagination.clamp_current();
        pagination
    }

    pub fn total(total: usize) -> Self {
        Self::new(PaginationConfig::new(total))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn current(mut self, current: usize) -> Self {
        self.config.current = current.max(1);
        self.clamp_current();
        self
    }

    pub fn page_size(mut self, page_size: usize) -> Self {
        self.config.page_size = page_size.max(1);
        self.clamp_current();
        self
    }

    pub fn show_total(mut self, show: bool) -> Self {
        self.config.show_total = show;
        self
    }

    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.config.show_size_changer = show;
        self
    }

    pub fn page_size_options(mut self, options: impl IntoIterator<Item = usize>) -> Self {
        self.page_size_options = options
            .into_iter()
            .filter(|option| *option > 0)
            .collect::<Vec<_>>();
        if self.page_size_options.is_empty() {
            self.page_size_options.push(self.config.page_size.max(1));
        }
        self
    }

    pub fn current_page(&self) -> usize {
        self.config.current
    }

    pub fn page_size_value(&self) -> usize {
        self.config.page_size
    }

    pub fn page_count(&self) -> usize {
        self.config
            .total
            .max(1)
            .div_ceil(self.config.page_size.max(1))
    }

    pub fn clicked_page(&self) -> Option<usize> {
        self.clicked_page
    }

    pub fn take_clicked_page(&mut self) -> Option<usize> {
        self.clicked_page.take()
    }

    pub fn changed_page_size(&self) -> Option<usize> {
        self.changed_page_size
    }

    pub fn take_changed_page_size(&mut self) -> Option<usize> {
        self.changed_page_size.take()
    }

    fn clamp_current(&mut self) {
        self.config.page_size = self.config.page_size.max(1);
        self.config.current = self.config.current.clamp(1, self.page_count());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageSlot {
    Page(usize),
    Ellipsis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaginationTarget {
    Prev,
    Next,
    Page(usize),
    PageSize(usize),
    Ellipsis,
}

#[derive(Debug, Clone)]
pub struct ShowSizeChanger {
    pub show: bool,
}

#[derive(Debug, Clone)]
pub struct ShowTotal {
    pub show: bool,
}

#[cfg(test)]
mod tests;

#[path = "pagination/geometry.rs"]
mod geometry;
#[path = "pagination/painting.rs"]
mod painting;

#[path = "pagination/component_contract.rs"]
mod component_contract;
