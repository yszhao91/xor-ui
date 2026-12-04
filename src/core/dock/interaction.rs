use super::*;

impl DockLayout {
    /// 获取所有面板的矩形区域（用于外部渲染内容）。
    pub fn get_panel_rects(&self) -> Vec<(String, Rect)> {
        let mut result = Vec::new();
        if let Some(root) = &self.root {
            self.collect_panel_rects(root, &mut result);
        }
        result
    }

    pub fn panel_rect(&self, panel_id: &str) -> Option<Rect> {
        self.node_rects.get(panel_id).copied()
    }

    pub fn get_active_panel_rects(&self) -> Vec<(String, Rect)> {
        self.get_active_tab_rects()
            .into_iter()
            .map(|(key, rect)| ((self.content_key_resolver)(&key).to_owned(), rect))
            .collect()
    }

    /// 可见标签的真实身份及几何；文件选择/关闭不能使用共享内容键代替身份。
    pub fn get_active_tab_rects(&self) -> Vec<(String, Rect)> {
        let mut result = Vec::new();
        if let Some(root) = &self.root {
            self.collect_active_panel_rects(root, &mut result);
        }
        result
    }

    pub fn panel_tab_keys(&self, panel_id: &str) -> Option<Vec<String>> {
        let root = self.root.as_ref()?;
        let DockNode::Panel { tabs, .. } = root.find_node(panel_id)? else {
            return None;
        };
        Some(tabs.iter().map(|tab| tab.key.clone()).collect())
    }

    /// 激活包含指定键的标签页；宿主无需了解该标签当前停靠在哪个节点。
    pub fn activate_tab_by_key(&mut self, tab_key: &str) -> bool {
        let Some((id, index)) = self.find_tab_location(tab_key) else {
            return false;
        };
        let Some(DockNode::Panel { active_tab, .. }) =
            self.root.as_mut().and_then(|r| r.find_node_mut(&id))
        else {
            return false;
        };
        let changed = *active_tab != index;
        *active_tab = index;
        changed
    }

    pub fn contains_tab_key(&self, tab_key: &str) -> bool {
        self.find_tab_location(tab_key).is_some()
    }

    /// 获取原标签的可见标题几何，供可访问导航和跨窗拖放定位；使用实际标题策略。
    pub fn tab_header_rect(&self, key: &str) -> Option<Rect> {
        let (id, index) = self.find_tab_location(key)?;
        let rect = self.panel_rect(&id)?;
        let panel = self.panel(&id)?;
        self.panel_tab_layouts(panel, rect)
            .into_iter()
            .find(|layout| layout.index == index)
            .map(|layout| layout.tab_rect)
    }

    pub fn panel_tab_close_rect(&self, panel_id: &str, tab_index: usize) -> Option<Rect> {
        let root = self.root.as_ref()?;
        let rect = self.panel_rect(panel_id)?;
        let panel = root.find_node(panel_id)?.panel_ref()?;
        self.panel_tab_layouts(panel, rect)
            .into_iter()
            .find(|layout| layout.index == tab_index)
            .and_then(|layout| layout.close_rect)
    }

    pub fn is_dragging_panel(&self) -> bool {
        self.dragging_panel.is_some()
    }

    pub fn dragging_panel_source_id(&self) -> Option<&str> {
        self.dragging_panel
            .as_ref()
            .map(|dragging| dragging.source_node_id.as_str())
    }

    pub fn drop_zone_count(&self) -> usize {
        self.drop_zones.len()
    }

    pub fn highlighted_drop_zone_count(&self) -> usize {
        self.drop_zones.iter().filter(|zone| zone.highlight).count()
    }

    pub fn split_ratio(&self, split_id: &str) -> Option<f32> {
        self.root
            .as_ref()
            .and_then(|root| Self::split_ratio_in_node(root, split_id))
    }

    pub fn is_resizing_split(&self) -> bool {
        self.resizing_split.is_some()
    }

    fn collect_panel_rects(&self, node: &DockNode, result: &mut Vec<(String, Rect)>) {
        match node {
            DockNode::Panel { id, .. } => {
                if let Some(rect) = self.node_rects.get(id) {
                    result.push((id.clone(), *rect));
                }
            }
            DockNode::Split { first, second, .. } => {
                self.collect_panel_rects(first, result);
                self.collect_panel_rects(second, result);
            }
        }
    }

    fn collect_active_panel_rects(&self, node: &DockNode, result: &mut Vec<(String, Rect)>) {
        match node {
            DockNode::Panel {
                id,
                tabs,
                active_tab,
                ..
            } => {
                if let (Some(rect), Some(tab)) = (self.node_rects.get(id), tabs.get(*active_tab)) {
                    result.push((tab.key.clone(), *rect));
                }
            }
            DockNode::Split { first, second, .. } => {
                self.collect_active_panel_rects(first, result);
                self.collect_active_panel_rects(second, result);
            }
        }
    }
}

#[path = "interaction/events.rs"]
mod events;
