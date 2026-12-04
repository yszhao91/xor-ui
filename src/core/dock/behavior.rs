use super::*;

impl DockLayout {
    /// 开始拖拽面板。
    pub fn start_drag(&mut self, node_id: String, tab_index: usize, start_pos: Point) {
        self.pending_tab_drag = None;
        if let Some(root) = &mut self.root
            && let Some(DockNode::Panel {
                tabs, active_tab, ..
            }) = root.find_node_mut(&node_id)
            && tab_index < tabs.len()
        {
            *active_tab = tab_index;
            self.dragging_panel = Some(DraggingPanel {
                source_node_id: node_id,
                tab_index,
                tab: tabs[tab_index].clone(),
                current_pos: start_pos,
                preview_container: None,
            });
            self.drag_events.push(DockDragEvent::Started {
                tab: tabs[tab_index].clone(),
                position: start_pos,
            });
        }
    }

    pub(super) fn begin_pending_tab_drag(
        &mut self,
        node_id: String,
        tab_index: usize,
        start_pos: Point,
    ) {
        if let Some(root) = &mut self.root
            && let Some(DockNode::Panel {
                tabs, active_tab, ..
            }) = root.find_node_mut(&node_id)
            && tab_index < tabs.len()
        {
            *active_tab = tab_index;
            self.pending_tab_drag = Some(PendingTabDrag {
                source_node_id: node_id,
                drag_start: start_pos,
                tab_key: tabs[tab_index].key.clone(),
                tab_instance: tabs[tab_index].instance_id(),
            });
        }
    }

    pub(super) fn update_pending_tab_drag(&mut self, current_pos: Point) {
        let Some(pending) = self.pending_tab_drag.clone() else {
            return;
        };

        let dx = current_pos.x - pending.drag_start.x;
        let dy = current_pos.y - pending.drag_start.y;
        if (dx * dx + dy * dy).sqrt() < DOCK_TAB_DRAG_THRESHOLD {
            return;
        }

        let Some(index) = self.panel(&pending.source_node_id).and_then(|panel| {
            panel.tabs.iter().position(|tab| {
                tab.key == pending.tab_key && tab.instance_id() == pending.tab_instance
            })
        }) else {
            self.pending_tab_drag = None;
            return;
        };
        self.start_drag(pending.source_node_id, index, pending.drag_start);
        self.update_drag(current_pos);
    }

    /// 更新拖拽位置
    pub fn update_drag(&mut self, current_pos: Point) {
        if let Some(dragging) = &mut self.dragging_panel {
            dragging.current_pos = current_pos;
            self.drag_events.push(DockDragEvent::Moved {
                position: current_pos,
            });
            self.generate_drop_zones(current_pos);
        }
    }

    /// 结束拖拽（执行停靠操作）
    pub fn end_drag(&mut self) {
        if let Some(mut dragging) = self.dragging_panel.take() {
            let index = self.panel(&dragging.source_node_id).and_then(|panel| {
                panel.tabs.iter().position(|tab| {
                    tab.key == dragging.tab.key && tab.instance_id() == dragging.tab.instance_id()
                })
            });
            let Some(index) = index else {
                self.drop_zones.clear();
                self.compute_layout();
                self.drag_events.push(DockDragEvent::Cancelled);
                return;
            };
            dragging.tab_index = index;
            // 查找高亮的停靠区域
            let highlighted_zone = self
                .drop_zones
                .iter()
                .find(|z| z.highlight)
                .map(|z| (z.target_node_id.clone(), z.direction));

            if let Some((target_node_id, direction)) = highlighted_zone {
                if target_node_id == dragging.source_node_id && direction == DockDirection::Center {
                    self.reorder_dragged_tab(
                        &target_node_id,
                        dragging.tab_index,
                        dragging.current_pos,
                    );
                } else {
                    self.dock_panel(
                        &dragging.source_node_id,
                        dragging.tab_index,
                        &target_node_id,
                        direction,
                    );
                }
            } else {
                self.detach_tab(
                    &dragging.source_node_id,
                    dragging.tab_index,
                    dragging.current_pos,
                );
            }
        }
        self.drop_zones.clear();
        self.compute_layout();
        self.drag_events.push(DockDragEvent::Ended);
    }

    fn detach_tab(&mut self, source_node_id: &str, index: usize, position: Point) -> bool {
        let Some(panel) = self.panel(source_node_id) else {
            return false;
        };
        let Some(tab) = panel.tabs.get(index) else {
            return false;
        };
        let Some(request) = self.prepare_panel_detach(tab, position) else {
            return false;
        };
        // 请求只冻结一次UI来源资格，原树继续拥有此Tab直到宿主commit。
        self.detach_requests.push(request);
        true
    }

    /// 由标签键请求浮动；用于面板右键菜单。
    pub fn detach_tab_by_key(&mut self, tab_key: &str, position: Point) -> bool {
        let Some((panel_id, tab_index)) = self.find_tab_location(tab_key) else {
            return false;
        };
        self.detach_tab(&panel_id, tab_index, position)
    }

    /// 由标签键关闭面板；最后一个面板节点也会被安全折叠。
    pub fn close_tab_by_key(&mut self, tab_key: &str) -> bool {
        self.take_tab_by_key(tab_key).is_some()
    }

    /// 按稳定键移除并返回标签，供原生跨窗口宿主完成所有权转移。
    pub fn take_tab_by_key(&mut self, tab_key: &str) -> Option<PanelTab> {
        // 内容入口可以定位锚点，但关闭/转移必须提供真实标签身份。
        if !self.all_tabs().iter().any(|tab| tab.key == tab_key) {
            return None;
        }
        let (panel_id, tab_index) = self.find_tab_location(tab_key)?;
        let root = self.root.take()?;
        let (remaining, removed) = Self::remove_tab_from_tree(root, &panel_id, tab_index);
        self.root = remaining;
        if removed.is_some() {
            self.compute_layout();
        }
        removed
    }

    pub fn take_detach_requests(&mut self) -> Vec<DockDetachRequest> {
        std::mem::take(&mut self.detach_requests)
    }
}

#[path = "behavior/insertion.rs"]
mod insertion;
#[path = "behavior/placement.rs"]
mod placement;
#[path = "behavior/tree.rs"]
mod tree;
