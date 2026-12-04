//! Tree 的不可变结构模型与展开视图。

use std::collections::{HashMap, HashSet};

use super::TreeNode;

#[derive(Debug, Clone)]
pub struct TreeModelRow {
    pub key: String,
    pub title: String,
    pub icon: Option<crate::core::SemanticIcon>,
    pub named_icon: Option<String>,
    pub expanded_icon: Option<String>,
    pub depth: usize,
    pub subtree_end: usize,
    pub has_children: bool,
    pub selectable: bool,
    pub checkable: bool,
}

/// 可跨帧共享的 Tree 结构模型。
#[derive(Debug, Clone, Default)]
pub struct TreeModel {
    rows: Vec<TreeModelRow>,
    key_to_index: HashMap<String, usize>,
}

impl TreeModel {
    pub fn from_nodes(nodes: &[TreeNode]) -> Self {
        let mut model = Self::default();
        append_nodes(nodes, 0, &mut model);
        model
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub(super) fn row(&self, index: usize) -> Option<&TreeModelRow> {
        self.rows.get(index)
    }

    pub(super) fn row_by_key(&self, key: &str) -> Option<(usize, &TreeModelRow)> {
        let index = *self.key_to_index.get(key)?;
        Some((index, &self.rows[index]))
    }

    pub(super) fn rows(&self) -> &[TreeModelRow] {
        &self.rows
    }

    pub(super) fn expandable_keys(&self) -> impl Iterator<Item = &str> {
        self.rows
            .iter()
            .filter(|row| row.has_children)
            .map(|row| row.key.as_str())
    }
}

/// 某一展开状态对应的可见行索引，不包含行内容副本。
#[derive(Debug, Clone, Default)]
pub struct TreeView {
    visible_indices: Vec<usize>,
    key_to_row: HashMap<String, usize>,
}

impl TreeView {
    pub fn new(model: &TreeModel, expanded_keys: &HashSet<String>) -> Self {
        let mut visible_indices = Vec::new();
        let mut key_to_row = HashMap::new();
        let mut index = 0;
        while let Some(row) = model.row(index) {
            key_to_row.insert(row.key.clone(), visible_indices.len());
            visible_indices.push(index);
            index = if row.has_children && !expanded_keys.contains(&row.key) {
                row.subtree_end
            } else {
                index + 1
            };
        }
        Self {
            visible_indices,
            key_to_row,
        }
    }

    pub fn len(&self) -> usize {
        self.visible_indices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible_indices.is_empty()
    }

    pub(super) fn model_index(&self, row: usize) -> Option<usize> {
        self.visible_indices.get(row).copied()
    }

    pub(super) fn row_index(&self, key: &str) -> Option<usize> {
        self.key_to_row.get(key).copied()
    }
}

fn append_nodes(nodes: &[TreeNode], depth: usize, model: &mut TreeModel) {
    for node in nodes {
        let index = model.rows.len();
        model.key_to_index.entry(node.key.clone()).or_insert(index);
        model.rows.push(TreeModelRow {
            key: node.key.clone(),
            title: node.title.clone(),
            icon: node.icon,
            named_icon: node.named_icon.clone(),
            expanded_icon: node.expanded_icon.clone(),
            depth,
            subtree_end: index + 1,
            has_children: !node.children.is_empty(),
            selectable: node.selectable,
            checkable: node.checkable,
        });
        append_nodes(&node.children, depth + 1, model);
        model.rows[index].subtree_end = model.rows.len();
    }
}
