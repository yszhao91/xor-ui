//! Descriptions data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 640.0;
const TITLE_HEIGHT: f32 = 34.0;
const ROW_HEIGHT: f32 = 42.0;
const EMPTY_HEIGHT: f32 = 92.0;
const LABEL_RATIO: f32 = 0.36;
const CELL_PADDING_X: f32 = 12.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptionsConfig {
    pub title: String,
    pub bordered: bool,
    pub column: usize,
}

impl Default for DescriptionsConfig {
    fn default() -> Self {
        Self {
            title: String::new(),
            bordered: false,
            column: 3,
        }
    }
}

impl DescriptionsConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn column(mut self, column: usize) -> Self {
        self.column = column.max(1);
        self
    }
}

#[derive(Debug, Clone)]
pub struct Descriptions {
    pub config: DescriptionsConfig,
    pub items: Vec<DescriptionsItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
}

impl Default for Descriptions {
    fn default() -> Self {
        Self::new(DescriptionsConfig::default())
    }
}

impl Descriptions {
    pub fn new(config: DescriptionsConfig) -> Self {
        Self {
            config,
            items: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.title = title.into();
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.config.bordered = bordered;
        self
    }

    pub fn column(mut self, column: usize) -> Self {
        self.config.column = column.max(1);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = DescriptionsItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: impl Into<DescriptionsItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    fn column_count(&self) -> usize {
        self.config.column.max(1)
    }

    fn title_height(&self) -> f32 {
        if self.config.title.is_empty() {
            0.0
        } else {
            TITLE_HEIGHT
        }
    }

    fn row_count(&self) -> usize {
        if self.items.is_empty() {
            return 0;
        }

        let columns = self.column_count();
        let mut rows = 1usize;
        let mut used = 0usize;
        for item in &self.items {
            let span = item.span.clamp(1, columns);
            if used > 0 && used + span > columns {
                rows += 1;
                used = 0;
            }
            used += span;
            if used >= columns {
                rows += 1;
                used = 0;
            }
        }
        if used == 0 {
            rows.saturating_sub(1)
        } else {
            rows
        }
    }

    fn content_height(&self) -> f32 {
        if self.items.is_empty() {
            EMPTY_HEIGHT
        } else {
            self.row_count() as f32 * ROW_HEIGHT
        }
    }

    fn natural_height(&self) -> f32 {
        self.title_height() + self.content_height()
    }

    fn item_cells(&self) -> Vec<(usize, usize, usize)> {
        let columns = self.column_count();
        let mut cells = Vec::with_capacity(self.items.len());
        let mut row = 0usize;
        let mut column = 0usize;

        for (index, item) in self.items.iter().enumerate() {
            let span = item.span.clamp(1, columns);
            if column > 0 && column + span > columns {
                row += 1;
                column = 0;
            }
            cells.push((index, row, column));
            column += span;
            if column >= columns {
                row += 1;
                column = 0;
            }
        }

        cells
    }

    fn label_width(cell_width: f32) -> f32 {
        (cell_width * LABEL_RATIO).clamp(82.0, cell_width * 0.52)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptionItem {
    pub label: String,
    pub content: String,
    pub span: usize,
}

impl DescriptionItem {
    pub fn new(label: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            content: content.into(),
            span: 1,
        }
    }

    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptionsItem {
    pub label: String,
    pub content: String,
    pub span: usize,
}

impl DescriptionsItem {
    pub fn new(label: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            content: content.into(),
            span: 1,
        }
    }

    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }
}

impl From<DescriptionItem> for DescriptionsItem {
    fn from(item: DescriptionItem) -> Self {
        Self {
            label: item.label,
            content: item.content,
            span: item.span,
        }
    }
}

#[cfg(test)]
mod tests;

#[path = "descriptions/component_contract.rs"]
mod component_contract;
