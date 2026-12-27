//! Tree component.
//!
//! Tree is a normal UI component rendered through `UIRenderContext`.
//! `Canvas` is reserved for custom wgpu/game viewport rendering, not for
//! standard controls such as Tree, Menu, Inspector fields, or lists.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;

use crate::core::component::{Component, ComponentTransform};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::{Rect, SemanticIcon, UIRenderContext};
use crate::general::{StyledIcon, StyledSurface};

#[path = "tree/model.rs"]
mod model;
pub use model::{TreeModel, TreeView};
#[path = "tree/virtual_window.rs"]
mod virtual_window;
use virtual_window::VisibleNode;
#[path = "tree/component.rs"]
mod component;
#[path = "tree/config.rs"]
mod config;
pub use config::TreeConfig;
mod inline_geometry;
mod keyboard;
#[path = "tree/render_helpers.rs"]
mod render_helpers;
#[path = "tree/scrollbar.rs"]
mod scrollbar;
#[path = "tree/selection.rs"]
mod selection;

#[path = "tree/node.rs"]
mod node;
pub use node::TreeNode;

#[derive(Debug, Clone)]
pub struct Tree {
    pub config: TreeConfig,
    pub nodes: Vec<TreeNode>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    model: Arc<TreeModel>,
    view: Arc<TreeView>,
    expanded_keys: Arc<HashSet<String>>,
    selected_keys: Arc<HashSet<String>>,
    selected_order: Arc<[String]>,
    primary_selected_key: Option<String>,
    checked_keys: Arc<HashSet<String>>,
    hovered_key: Option<String>,
    press_handled: bool,
    scroll_row: usize,
    focus: super::collection_navigation::CollectionFocus,
    scrollbar: super::collection_scroll::CollectionScrollbar,
}

impl Default for Tree {
    fn default() -> Self {
        Self {
            config: TreeConfig::default(),
            nodes: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (280.0, 320.0),
            model: Arc::default(),
            view: Arc::default(),
            expanded_keys: Arc::default(),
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
}

impl Tree {
    pub fn new(config: TreeConfig, nodes: Vec<TreeNode>) -> Self {
        let model = Arc::new(TreeModel::from_nodes(&nodes));
        let expanded_keys = if config.default_expand_all {
            model.expandable_keys().map(str::to_string).collect()
        } else {
            HashSet::new()
        };
        let view = Arc::new(TreeView::new(&model, &expanded_keys));
        Self {
            config,
            nodes,
            model,
            view,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (280.0, 320.0),
            expanded_keys: Arc::new(expanded_keys),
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

    pub fn default_tree(nodes: Vec<TreeNode>) -> Self {
        Self::new(TreeConfig::default(), nodes)
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn expanded_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expanded_keys = Arc::new(keys.into_iter().map(Into::into).collect());
        self.rebuild_view();
        self
    }

    pub fn selected_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let keys = keys.into_iter().map(Into::into).collect::<Vec<_>>();
        self.primary_selected_key = keys.last().cloned();
        self.selected_keys = Arc::new(keys.iter().cloned().collect());
        self.selected_order = Arc::from(keys);
        self
    }

    /// 恢复由宿主保存的悬停行，适用于每帧重建视图的编辑器面板。
    pub fn hovered_key(mut self, key: Option<impl Into<String>>) -> Self {
        self.hovered_key = key.map(Into::into);
        self
    }

    /// 外部保留同一行身份时更新悬停，不重建目录模型。
    pub fn set_hovered_key(&mut self, key: Option<String>) {
        self.hovered_key = key;
    }
    pub fn hovered_row_key(&self) -> Option<&str> {
        self.hovered_key.as_deref()
    }
    /// 显式指定多选集合中的主选项，用于 Inspector 与范围选择锚点。
    pub fn primary_selected_key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if self.selected_keys.contains(&key) {
            self.primary_selected_key = Some(key);
        }
        self
    }

    pub fn checked_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.checked_keys = Arc::new(keys.into_iter().map(Into::into).collect());
        self
    }

    /// 设置视口顶部对应的可见行，用于宿主保存滚动状态。
    pub fn scroll_row(mut self, row: usize) -> Self {
        self.scroll_row = row;
        self
    }

    pub fn set_expanded_keys(&mut self, keys: impl IntoIterator<Item = impl Into<String>>) {
        self.expanded_keys = Arc::new(keys.into_iter().map(Into::into).collect());
        self.rebuild_view();
    }

    pub fn set_selected_keys(&mut self, keys: impl IntoIterator<Item = impl Into<String>>) {
        let keys = keys.into_iter().map(Into::into).collect::<Vec<_>>();
        self.primary_selected_key = keys.last().cloned();
        self.selected_keys = Arc::new(keys.iter().cloned().collect());
        self.selected_order = Arc::from(keys);
    }

    pub fn set_checked_keys(&mut self, keys: impl IntoIterator<Item = impl Into<String>>) {
        self.checked_keys = Arc::new(keys.into_iter().map(Into::into).collect());
    }

    pub fn get_selected_keys(&self) -> Vec<String> {
        self.selected_keys_in_tree_order()
    }

    pub fn get_expanded_keys(&self) -> Vec<String> {
        self.expanded_keys.iter().cloned().collect()
    }
    /// 保留组件身份地调整可见起始行，供宿主键盘导航保证选中行可见。
    pub fn set_scroll_row(&mut self, row: usize) {
        self.scroll_row = row.min(self.visible_row_count().saturating_sub(1));
    }

    pub fn get_checked_keys(&self) -> Vec<String> {
        self.checked_keys.iter().cloned().collect()
    }

    pub fn selected_key(&self) -> Option<&str> {
        self.primary_selected_key
            .as_deref()
            .or_else(|| self.selected_keys.iter().next().map(String::as_str))
    }

    pub fn is_selected(&self, key: &str) -> bool {
        self.selected_keys.contains(key)
    }

    pub fn is_expanded(&self, key: &str) -> bool {
        self.expanded_keys.contains(key)
    }

    pub fn is_checked(&self, key: &str) -> bool {
        self.checked_keys.contains(key)
    }

    fn toggle_expand(&mut self, key: &str) {
        let expanded = Arc::make_mut(&mut self.expanded_keys);
        if expanded.contains(key) {
            expanded.remove(key);
        } else {
            expanded.insert(key.to_string());
        }
        self.rebuild_view();
    }
}

#[derive(Debug, Clone)]
pub struct DirectoryTree {
    pub tree: Tree,
}

impl DirectoryTree {
    pub fn new(nodes: Vec<TreeNode>) -> Self {
        Self {
            tree: Tree::new(
                TreeConfig::new()
                    .show_line(true)
                    .selectable(true)
                    .default_expand_all(true),
                nodes,
            ),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNodeDraggable {
    pub draggable: bool,
}

#[cfg(test)]
#[path = "tree/tests.rs"]
mod tests;
