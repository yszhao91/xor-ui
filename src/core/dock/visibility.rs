//! 面板显隐只影响几何，不取出标签或改写分割比例，恢复时保留原拓扑。
use super::*;
impl DockLayout {
    /// 重置布局或装载新树时清理旧显隐资格，防止相同 ID 意外沿用旧窗口状态。
    pub fn show_all_panels(&mut self) {
        self.hidden_panels.clear();
        self.maximized_panel = None;
        self.compute_layout();
    }
    pub(super) fn node_is_visible(&self, node: &DockNode) -> bool {
        match node {
            DockNode::Panel { id, .. } => {
                self.preview_container_id() == Some(id.as_str())
                    || (node.panel_ref().is_some_and(|panel| panel.has_geometry())
                        && self.maximized_panel.as_ref().map_or_else(
                            || !self.hidden_panels.contains(id),
                            |maximized| maximized == id,
                        ))
            }
            DockNode::Split { first, second, .. } => {
                self.node_is_visible(first) || self.node_is_visible(second)
            }
        }
    }
    /// 隐藏/显示整个原面板组；未知 ID 返回 false，原标签、活动页和分割比例均保留。
    pub fn set_panel_visible(&mut self, id: &str, visible: bool) -> bool {
        if !self
            .root
            .as_ref()
            .and_then(|root| root.find_node(id))
            .is_some_and(|node| matches!(node, DockNode::Panel { .. }))
        {
            return false;
        }
        let restore = self
            .maximized_panel
            .as_deref()
            .is_some_and(|maximized| (visible && maximized != id) || (!visible && maximized == id));
        if restore {
            self.maximized_panel = None;
        }
        let changed = if visible {
            self.hidden_panels.remove(id)
        } else {
            self.hidden_panels.insert(id.into())
        };
        if changed || restore {
            self.cancel_active_drag();
            self.compute_layout();
        }
        changed || restore
    }
    /// 查询组显隐；缺失面板不被视作可见。
    pub fn is_panel_visible(&self, id: &str) -> bool {
        self.root
            .as_ref()
            .and_then(|root| root.find_node(id))
            .is_some_and(|node| {
                matches!(node, DockNode::Panel { .. }) && self.node_is_visible(node)
            })
    }
    /// 返回指定标签所属的原组 ID；用于主侧栏和 Panel 的分区显隐。
    pub fn panel_for_tab(&self, key: &str) -> Option<String> {
        self.find_tab_location(key).map(|(id, _)| id)
    }
    /// 返回当前隐藏组 ID，供宿主布局持久化；只输出仍存在的组。
    pub fn hidden_panel_ids(&self) -> Vec<String> {
        let mut ids = self
            .hidden_panels
            .iter()
            .filter(|id| {
                self.root
                    .as_ref()
                    .and_then(|root| root.find_node(id))
                    .is_some()
            })
            .cloned()
            .collect::<Vec<_>>();
        ids.sort();
        ids
    }
    /// 最大化指定面板组；None 恢复原布局。原树、比例与显隐偏好均不变。
    pub fn set_maximized_panel(&mut self, id: Option<&str>) -> bool {
        if let Some(id) = id
            && !self
                .root
                .as_ref()
                .and_then(|root| root.find_node(id))
                .and_then(DockNode::panel_ref)
                .is_some_and(|panel| panel.has_geometry())
        {
            return false;
        }
        if self.maximized_panel.as_deref() == id {
            return false;
        }
        self.maximized_panel = id.map(str::to_string);
        self.cancel_active_drag();
        self.compute_layout();
        true
    }
    /// 当前最大化组；宿主可连同树/显隐状态序列化。
    pub fn maximized_panel(&self) -> Option<&str> {
        self.maximized_panel.as_deref()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hiding_region_reclaims_space_without_losing_ratios_tabs_or_hit_boundaries() {
        let root = DockNode::new_split(
            "root".into(),
            SplitDirection::Horizontal,
            0.25,
            DockNode::new_panel("sidebar".into(), PanelTab::new("files", "文件")),
            DockNode::new_panel("editor".into(), PanelTab::new("scene", "场景")),
        );
        let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 1000.0, 600.0)).with_root(root);
        dock.layout();
        let before = dock.panel_rect("sidebar").unwrap();
        assert!(dock.set_panel_visible("sidebar", false));
        assert!(dock.panel_rect("sidebar").is_none());
        assert_eq!(dock.panel_rect("editor").unwrap().width, 1000.0);
        assert!(dock.contains_tab_key("files"));
        assert!(dock.set_maximized_panel(Some("editor")));
        assert_eq!(dock.panel_rect("editor").unwrap().width, 1000.0);
        assert!(dock.set_maximized_panel(None));
        assert_eq!(dock.hidden_panel_ids(), vec!["sidebar"]);
        assert!(dock.set_panel_visible("sidebar", true));
        assert_eq!(dock.panel_rect("sidebar").unwrap(), before);
    }
}
