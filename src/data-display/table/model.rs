//! Table 行、列与状态数据。
use super::*;

#[derive(Debug, Clone)]
pub(super) struct RowLayout {
    pub(super) row_index: usize,
    pub(super) row_rect: Rect,
    pub(super) expanded_rect: Option<Rect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRow {
    pub key: String,
    pub cells: Vec<TableCell>,
    pub disabled: bool,
    pub expand_content: Option<String>,
}

impl TableRow {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            cells: Vec::new(),
            disabled: false,
            expand_content: None,
        }
    }

    pub fn values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.cells = values.into_iter().map(TableCell::new).collect();
        self
    }

    pub fn cells(mut self, cells: impl IntoIterator<Item = TableCell>) -> Self {
        self.cells = cells.into_iter().collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn expandable(mut self, content: impl Into<String>) -> Self {
        self.expand_content = Some(content.into());
        self
    }

    pub(super) fn value_for_column(&self, column_key: &str, column_index: usize) -> &str {
        self.cells
            .iter()
            .find(|cell| cell.column_key.as_deref() == Some(column_key))
            .or_else(|| self.cells.get(column_index))
            .map(|cell| cell.value.as_str())
            .unwrap_or("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableCell {
    pub column_key: Option<String>,
    pub value: String,
}

impl TableCell {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            column_key: None,
            value: value.into(),
        }
    }

    pub fn keyed(column_key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            column_key: Some(column_key.into()),
            value: value.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TablePagination {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
}

impl Default for TablePagination {
    fn default() -> Self {
        Self {
            current: 1,
            page_size: 10,
            total: 0,
        }
    }
}

impl TablePagination {
    pub fn new(page_size: usize) -> Self {
        Self {
            page_size: page_size.max(1),
            ..Self::default()
        }
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = current.max(1);
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub(super) fn with_total(mut self, total: usize) -> Self {
        if self.total == 0 {
            self.total = total;
        }
        self
    }
}

#[derive(Debug, Clone)]
pub struct Column {
    pub title: String,
    pub key: String,
    pub width: Option<f32>,
}

impl From<Column> for TableColumn {
    fn from(column: Column) -> Self {
        Self {
            title: column.title,
            key: column.key,
            width: column.width,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ColumnGroup {
    pub title: String,
    pub children: Vec<Column>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnType {
    Text,
    Number,
    Date,
}

#[derive(Debug, Clone, Default)]
pub struct TableSelection {
    pub selected_keys: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TableExpandable {
    pub expanded_keys: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TableSorter {
    pub column_key: String,
    pub order: TableSortOrder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableSortOrder {
    Ascend,
    Descend,
}

#[derive(Debug, Clone)]
pub struct TableFilter {
    pub column_key: String,
    pub values: Vec<String>,
}
