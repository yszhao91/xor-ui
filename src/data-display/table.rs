//! Table data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{Size, TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 720.0;
const MIN_WIDTH: f32 = 220.0;
const EMPTY_HEIGHT: f32 = 104.0;
const CELL_PADDING_X: f32 = 12.0;
const EXPAND_ICON_SIZE: f32 = 14.0;
const PAGINATION_HEIGHT: f32 = 42.0;
const PAGER_BUTTON_SIZE: f32 = 24.0;

#[derive(Debug, Clone)]
pub struct TableConfig {
    pub columns: Vec<TableColumn>,
    pub bordered: bool,
    pub size: Size,
}

impl Default for TableConfig {
    fn default() -> Self {
        Self {
            columns: Vec::new(),
            bordered: true,
            size: Size::Middle,
        }
    }
}

impl TableConfig {
    pub fn new(columns: impl IntoIterator<Item = TableColumn>) -> Self {
        Self {
            columns: columns.into_iter().collect(),
            ..Self::default()
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub title: String,
    pub key: String,
    pub width: Option<f32>,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            key: key.into(),
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(32.0));
        self
    }
}

#[derive(Debug, Clone)]
pub struct Table {
    pub config: TableConfig,
    pub rows: Vec<TableRow>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
    pub selection: TableSelection,
    pub expandable: TableExpandable,
    pub sorter: Option<TableSorter>,
    pub pagination: Option<TablePagination>,
    hovered_row_key: Option<String>,
    pressed_row_key: Option<String>,
    clicked_row_key: Option<String>,
    clicked_column_key: Option<String>,
    viewport_height: Option<f32>,
    scroll_offset: f32,
    focus: super::collection_navigation::CollectionFocus,
    scrollbar: super::collection_scroll::CollectionScrollbar,
}

impl Default for Table {
    fn default() -> Self {
        Self::new(TableConfig::default())
    }
}

impl Table {
    pub fn new(config: TableConfig) -> Self {
        Self {
            config,
            rows: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
            selection: TableSelection::default(),
            expandable: TableExpandable::default(),
            sorter: None,
            pagination: None,
            hovered_row_key: None,
            pressed_row_key: None,
            clicked_row_key: None,
            clicked_column_key: None,
            viewport_height: None,
            scroll_offset: 0.0,
            focus: Default::default(),
            scrollbar: Default::default(),
        }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.config.columns = columns.into_iter().collect();
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.config.bordered = bordered;
        self
    }

    pub fn size_variant(mut self, size: Size) -> Self {
        self.config.size = size;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(MIN_WIDTH);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows = rows.into_iter().collect();
        if let Some(pagination) = &mut self.pagination {
            pagination.total = self.rows.len();
        }
        self
    }

    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        if let Some(pagination) = &mut self.pagination {
            pagination.total = self.rows.len();
        }
        self
    }

    pub fn pagination(mut self, pagination: TablePagination) -> Self {
        self.pagination = Some(pagination.with_total(self.rows.len()));
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn selected_keys(&self) -> &[String] {
        &self.selection.selected_keys
    }

    pub fn hovered_row_key(&self) -> Option<&str> {
        self.hovered_row_key.as_deref()
    }

    pub fn clicked_row_key(&self) -> Option<&str> {
        self.clicked_row_key.as_deref()
    }

    pub fn take_clicked_row_key(&mut self) -> Option<String> {
        self.clicked_row_key.take()
    }

    pub fn clicked_column_key(&self) -> Option<&str> {
        self.clicked_column_key.as_deref()
    }

    pub fn take_clicked_column_key(&mut self) -> Option<String> {
        self.clicked_column_key.take()
    }

    fn render_sort_icon(
        &self,
        ctx: &mut UIRenderContext,
        column_key: &str,
        rect: Rect,
        color: [f32; 4],
    ) {
        let Some(sorter) = &self.sorter else {
            let _ = ctx.draw_semantic_icon(
                SemanticIcon::ChevronDown,
                Point::new(rect.right() - 22.0, rect.y + rect.height / 2.0 - 5.0),
                10.0,
                [color[0], color[1], color[2], 0.32],
            );
            return;
        };
        if sorter.column_key != column_key {
            let _ = ctx.draw_semantic_icon(
                SemanticIcon::ChevronDown,
                Point::new(rect.right() - 22.0, rect.y + rect.height / 2.0 - 5.0),
                10.0,
                [color[0], color[1], color[2], 0.32],
            );
            return;
        }

        let icon = match sorter.order {
            TableSortOrder::Ascend => SemanticIcon::ChevronUp,
            TableSortOrder::Descend => SemanticIcon::ChevronDown,
        };
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(rect.right() - 22.0, rect.y + rect.height / 2.0 - 5.0),
            10.0,
            current_theme().colors.primary,
        );
    }
}

#[path = "table/component.rs"]
mod component;
#[path = "table/geometry.rs"]
mod geometry;
#[path = "table/interaction.rs"]
mod interaction;
#[path = "table/model.rs"]
mod model;
#[path = "table/render.rs"]
mod render;
use model::RowLayout;
pub use model::*;
#[path = "table/scrollbar.rs"]
mod scrollbar;
#[cfg(test)]
#[path = "table/tests.rs"]
mod tests;
