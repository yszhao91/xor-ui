//! 组内拖动只改原标签顺序与活动下标，不移除并重建面板节点。
use super::*;
impl DockLayout {
    pub(super) fn reorder_dragged_tab(&mut self, id: &str, from: usize, point: Point) {
        let Some(rect) = self.panel_rect(id) else {
            return;
        };
        let Some(panel) = self.panel(id) else {
            return;
        };
        let to = self
            .panel_tab_layouts(panel, rect)
            .iter()
            .position(|layout| point.x < layout.tab_rect.x + layout.tab_rect.width * 0.5)
            .unwrap_or(panel.tabs.len());
        let Some(DockNode::Panel {
            tabs, active_tab, ..
        }) = self.root.as_mut().and_then(|root| root.find_node_mut(id))
        else {
            return;
        };
        if from >= tabs.len() {
            return;
        }
        let tab = tabs.remove(from);
        let to = if to > from { to - 1 } else { to }.min(tabs.len());
        tabs.insert(to, tab);
        *active_tab = to;
    }
}
