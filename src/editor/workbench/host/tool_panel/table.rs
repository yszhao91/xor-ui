//! 通用只读表格与选择状态。

use std::collections::BTreeMap;

use super::{EditorToolColumnId, EditorToolRowId, EditorToolTableId};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorToolTableAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolTableColumn {
    pub id: EditorToolColumnId,
    pub label: String,
    pub width_weight: f32,
    pub align: EditorToolTableAlign,
}

impl EditorToolTableColumn {
    pub fn new(id: impl Into<EditorToolColumnId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            width_weight: 1.0,
            align: EditorToolTableAlign::Left,
        }
    }
}

/// 表格单元格是呈现文本，不承担字段编辑语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolTableRow {
    pub id: EditorToolRowId,
    pub cells: BTreeMap<EditorToolColumnId, String>,
    pub enabled: bool,
}

impl EditorToolTableRow {
    pub fn new(id: impl Into<EditorToolRowId>) -> Self {
        Self {
            id: id.into(),
            cells: BTreeMap::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorToolTableSelectionMode {
    #[default]
    None,
    Single,
    Multiple,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorToolTableSelection {
    pub mode: EditorToolTableSelectionMode,
    pub selected_rows: Vec<EditorToolRowId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolTable {
    pub id: EditorToolTableId,
    pub columns: Vec<EditorToolTableColumn>,
    pub rows: Vec<EditorToolTableRow>,
    pub selection: EditorToolTableSelection,
    pub empty_message: String,
}

impl EditorToolTable {
    pub fn new(id: impl Into<EditorToolTableId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            selection: EditorToolTableSelection::default(),
            empty_message: String::new(),
        }
    }
}
