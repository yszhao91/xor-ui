//! Tree 节点的序列化结构与纯数据构造。
use crate::core::SemanticIcon;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub key: String,
    pub title: String,
    /// 语义图标属于节点呈现数据；旧序列化节点省略时沿用无图标布局。
    #[serde(default)]
    pub icon: Option<SemanticIcon>,
    #[serde(default)]
    pub named_icon: Option<String>,
    #[serde(default)]
    pub expanded_icon: Option<String>,
    pub children: Vec<TreeNode>,
    pub selectable: bool,
    pub checkable: bool,
}

impl TreeNode {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            named_icon: None,
            expanded_icon: None,
            children: Vec::new(),
            selectable: true,
            checkable: true,
        }
    }

    /// 设置与编辑器领域无关的通用语义图标。
    pub fn with_icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 绑定已注册的完整图标键，例如material:rust。
    pub fn with_icon_key(mut self, key: impl Into<String>) -> Self {
        self.named_icon = Some(key.into());
        self
    }
    /// 展开态图标独立贡献，Tree不解释文件格式或主题名称。
    pub fn with_expanded_icon_key(mut self, key: impl Into<String>) -> Self {
        self.expanded_icon = Some(key.into());
        self
    }
    pub fn with_children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn checkable(mut self, checkable: bool) -> Self {
        self.checkable = checkable;
        self
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tree_node_semantic_icon_keeps_old_serialization_and_virtualized_row_identity() {
        let legacy: TreeNode = serde_json::from_str(
            r#"{"key":"old","title":"Old","children":[],"selectable":true,"checkable":true}"#,
        )
        .unwrap();
        assert_eq!(legacy.icon, None);
        let node = TreeNode::new("terrain", "地形").with_icon(SemanticIcon::Terrain);
        let encoded = serde_json::to_string(&node).unwrap();
        let decoded: TreeNode = serde_json::from_str(&encoded).unwrap();
        let tree = super::super::Tree::new(super::super::TreeConfig::new(), vec![decoded]);
        let row = tree.visible_nodes().remove(0);
        assert_eq!(
            (row.key.as_str(), row.icon),
            ("terrain", Some(SemanticIcon::Terrain))
        );
    }
}
