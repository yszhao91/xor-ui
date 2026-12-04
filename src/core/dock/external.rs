//! 原生窗口之间的 Dock 预览与标签所有权转移。

use super::*;

impl DockLayout {
    /// 取出当前窗口产生的拖动生命周期事件。
    pub fn take_drag_events(&mut self) -> Vec<DockDragEvent> {
        std::mem::take(&mut self.drag_events)
    }

    /// 在另一原生窗口内显示可停靠区域与标签幽灵。
    pub fn preview_external_drag(&mut self, tab: PanelTab, point: Point) -> bool {
        let preview_container = self
            .external_drag_preview
            .as_ref()
            .filter(|drag| drag.tab.key == tab.key)
            .and_then(|drag| drag.preview_container.clone());
        if preview_container.is_none() {
            self.clear_preview_qualification();
        }
        self.external_drag_preview = Some(ExternalDragPreview {
            tab,
            current_pos: point,
            preview_container,
        });
        self.generate_drop_zones(point);
        !self.drop_zones.is_empty()
    }

    /// 清理跨窗口拖动的临时视觉状态。
    pub fn clear_external_drag_preview(&mut self) -> bool {
        if self.external_drag_preview.take().is_none() {
            return false;
        }
        self.compute_layout();
        // 原生协调器在Started后清理跨窗预览，不能擦掉同次Move刚生成的本地停靠目标。
        if let Some(position) = self.dragging_panel.as_ref().map(|drag| drag.current_pos) {
            self.generate_drop_zones(position);
        } else {
            self.drop_zones.clear();
        }
        true
    }

    /// 取消源窗口中仍在进行的本地拖动，不产生浮动窗口请求。
    pub fn cancel_active_drag(&mut self) -> bool {
        let (changed, needs_layout) = self.cancel_active_drag_state();
        if needs_layout {
            self.compute_layout();
        }
        changed
    }

    /// 同一取消所有者供整批元数据提交复用；不在提交前重复计算几何。
    pub(super) fn cancel_active_drag_state(&mut self) -> (bool, bool) {
        // 每项都必须清理：外部预览存在时也不能短路，遗留分隔条捕获或方向光标。
        let header = self.header_pressed.take().is_some();
        let header_hover = self.header_hovered.take().is_some();
        let dragging = self.dragging_panel.take().is_some();
        let pending = self.pending_tab_drag.take().is_some();
        let external = self.external_drag_preview.take().is_some();
        let resizing = self.resizing_split.take().is_some();
        let changed = dragging || pending || external || resizing || !self.drop_zones.is_empty();
        self.drop_zones.clear();
        if changed {
            self.drag_events.push(DockDragEvent::Cancelled);
        }
        (changed || header || header_hover, changed)
    }

    /// 外部原Tab只在目标资格成立后提交；原作者仍由宿主唯一持有。
    pub fn dock_external_tab(&mut self, tab: PanelTab, point: Point) -> bool {
        if self.contains_tab_key(&tab.key) {
            return false;
        }
        let changed = if self.root.is_none() {
            self.new_container_intent(DockDirection::Center)
                .is_some_and(|intent| match intent {
                    DockContainerIntent::Create(container) => {
                        self.attach_tab_at_edge(tab, DockDirection::Center, container)
                    }
                    DockContainerIntent::Existing(id) => {
                        self.attach_tab_to_panel(tab, &id, DockDirection::Center, None)
                    }
                })
        } else {
            self.preview_external_drag(tab.clone(), point);
            let target = self
                .drop_zones
                .iter()
                .find(|zone| zone.highlight)
                .map(|zone| (zone.target_node_id.clone(), zone.direction));
            match target {
                Some((id, direction)) if id == DOCK_ROOT_EDGE_TARGET => self
                    .new_container_intent(direction)
                    .is_some_and(|intent| match intent {
                        DockContainerIntent::Create(container) => {
                            self.attach_tab_at_edge(tab, direction, container)
                        }
                        DockContainerIntent::Existing(id) => {
                            self.attach_tab_to_panel(tab, &id, DockDirection::Center, None)
                        }
                    }),
                Some((id, direction)) => self.attach_tab_to_panel(tab, &id, direction, None),
                None => false,
            }
        };
        self.clear_external_drag_preview();
        changed
    }

    /// 当前布局内全部标签的快照，用于独立窗口关闭时安全回收。
    pub fn all_tabs(&self) -> Vec<PanelTab> {
        fn collect(node: &DockNode, tabs: &mut Vec<PanelTab>) {
            match node {
                DockNode::Panel {
                    tabs: panel_tabs, ..
                } => tabs.extend(panel_tabs.iter().cloned()),
                DockNode::Split { first, second, .. } => {
                    collect(first, tabs);
                    collect(second, tabs);
                }
            }
        }

        let mut tabs = Vec::new();
        if let Some(root) = &self.root {
            collect(root, &mut tabs);
        }
        tabs
    }
}
