//! Tree 的可见窗口、命中与勾选操作。

use std::collections::HashSet;
use std::sync::Arc;

use crate::core::Point;

use super::{Tree, TreeConfig, TreeModel, TreeView};

const MAX_MATERIALIZED_ROWS: usize = 200;

#[derive(Debug, Clone)]
pub(super) struct VisibleNode {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) icon: Option<crate::core::SemanticIcon>,
    pub(super) named_icon: Option<String>,
    pub(super) depth: usize,
    pub(super) row_index: usize,
    pub(super) has_children: bool,
    pub(super) selectable: bool,
    pub(super) checkable: bool,
}

impl Tree {
    /// 构造使用共享结构和展开视图的 Tree，不复制节点或索引。
    pub fn virtualized(
        config: TreeConfig,
        model: Arc<TreeModel>,
        view: Arc<TreeView>,
        expanded_keys: Arc<HashSet<String>>,
    ) -> Self {
        Self {
            config,
            nodes: Vec::new(),
            model,
            view,
            transform: Default::default(),
            layout_props: Default::default(),
            size: (280.0, 320.0),
            expanded_keys,
            selected_keys: Arc::default(),
            selected_order: Arc::default(),
            primary_selected_key: None,
            checked_keys: Arc::default(),
            hovered_key: None,
            press_handled: false,
            scroll_row: 0,
            focus: Default::default(),
            scrollbar: Default::default(),
        }
    }

    /// 复用宿主按选择 revision 缓存的集合和稳定顺序。
    pub fn shared_selected_keys(
        mut self,
        keys: Arc<HashSet<String>>,
        order: Arc<[String]>,
    ) -> Self {
        self.primary_selected_key = order.last().cloned();
        self.selected_keys = keys;
        self.selected_order = order;
        self
    }

    /// 当前展开状态下的总可见行数。
    pub fn visible_row_count(&self) -> usize {
        self.view.len()
    }

    /// 本帧最多创建的行视图数量，用于大型数据集性能验收。
    pub fn materialized_row_count(&self) -> usize {
        self.viewport_row_capacity().min(self.visible_row_count())
    }

    pub(super) fn rebuild_view(&mut self) {
        self.view = Arc::new(TreeView::new(&self.model, &self.expanded_keys));
    }

    pub(super) fn viewport_row_capacity(&self) -> usize {
        ((self.size.1 / self.config.row_height.max(1.0))
            .ceil()
            .max(1.0) as usize)
            .min(MAX_MATERIALIZED_ROWS)
    }

    pub(super) fn effective_scroll_row(&self) -> usize {
        self.scroll_row.min(
            self.visible_row_count()
                .saturating_sub(self.full_row_capacity()),
        )
    }

    pub(super) fn visible_nodes(&self) -> Vec<VisibleNode> {
        let start = self.effective_scroll_row();
        self.visible_range(start, start.saturating_add(self.viewport_row_capacity()))
    }

    pub(super) fn visible_range(&self, start: usize, end: usize) -> Vec<VisibleNode> {
        let end = end.min(self.view.len());
        (start.min(end)..end)
            .filter_map(|row_index| {
                let model_index = self.view.model_index(row_index)?;
                let row = self.model.row(model_index)?;
                Some(VisibleNode {
                    key: row.key.clone(),
                    title: row.title.clone(),
                    icon: row.icon,
                    named_icon: if self.expanded_keys.contains(&row.key) {
                        row.expanded_icon.clone().or_else(|| row.named_icon.clone())
                    } else {
                        row.named_icon.clone()
                    },
                    depth: row.depth,
                    row_index,
                    has_children: row.has_children,
                    selectable: row.selectable,
                    checkable: row.checkable,
                })
            })
            .collect()
    }

    pub(super) fn visible_row_index(&self, key: &str) -> Option<usize> {
        self.view.row_index(key)
    }

    pub(super) fn row_at(&self, pos: Point) -> Option<VisibleNode> {
        if pos.x < 0.0 || pos.y < 0.0 || pos.x > self.content_width() || pos.y > self.size.1 {
            return None;
        }
        let row_index = self
            .effective_scroll_row()
            .saturating_add((pos.y / self.config.row_height).floor() as usize);
        self.visible_range(row_index, row_index.saturating_add(1))
            .into_iter()
            .next()
    }

    pub(super) fn node_check_state(&self, key: &str) -> (bool, bool) {
        if self.checked_keys.contains(key) {
            return (true, false);
        }
        let Some((index, row)) = self.model.row_by_key(key) else {
            return (false, false);
        };
        let descendants = &self.model.rows()[index + 1..row.subtree_end];
        if descendants.is_empty() {
            return (false, false);
        }
        let count = descendants
            .iter()
            .filter(|child| self.checked_keys.contains(&child.key))
            .count();
        match count {
            0 => (false, false),
            count if count == descendants.len() => (true, false),
            _ => (false, true),
        }
    }

    pub(super) fn toggle_checked(&mut self, key: &str) {
        let Some((index, row)) = self.model.row_by_key(key) else {
            return;
        };
        let keys = self.model.rows()[index..row.subtree_end]
            .iter()
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        let checked = Arc::make_mut(&mut self.checked_keys);
        let should_check = !keys.iter().all(|item| checked.contains(item));
        for item in keys {
            if should_check {
                checked.insert(item);
            } else {
                checked.remove(&item);
            }
        }
    }
}
