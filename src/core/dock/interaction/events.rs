//! 原Dock指针事件叶；查询与几何仍归原布局。
use super::*;
impl DockLayout {
    fn tab_close_index_at(
        &self,
        panel: DockPanelRef<'_>,
        rect: Rect,
        point: Point,
    ) -> Option<usize> {
        self.panel_tab_layouts(panel, rect)
            .into_iter()
            .find_map(|layout| {
                layout
                    .close_rect
                    .filter(|close_rect| close_rect.contains(point))
                    .map(|_| layout.index)
            })
    }

    fn tab_index_at(&self, panel: DockPanelRef<'_>, rect: Rect, point: Point) -> Option<usize> {
        if point.y < rect.y || point.y > rect.y + DOCK_TAB_BAR_HEIGHT {
            return None;
        }

        self.panel_tab_layouts(panel, rect)
            .into_iter()
            .find(|layout| layout.tab_rect.contains(point))
            .map(|layout| layout.index)
    }

    pub(in crate::core::dock) fn dispatch_event(&mut self, event: &UiEvent) -> EventPropagation {
        match event {
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(pos) = event.pointer_position() else {
                    return EventPropagation::Continue;
                };
                let panel_rects = self.get_panel_rects();
                let close_hit = panel_rects.iter().find_map(|(node_id, rect)| {
                    if !rect.contains(pos) {
                        return None;
                    }

                    self.root
                        .as_ref()
                        .and_then(|root| root.find_node(node_id))
                        .and_then(DockNode::panel_ref)
                        .and_then(|panel| self.tab_close_index_at(panel, *rect, pos))
                        .map(|tab_index| (node_id.clone(), tab_index))
                });

                if let Some((node_id, tab_index)) = close_hit {
                    self.close_tab(&node_id, tab_index);
                    self.compute_layout();
                    return EventPropagation::Stop;
                }

                if let Some((split_id, handle)) = self.split_handle_at(pos) {
                    self.begin_split_resize(split_id, handle);
                    return EventPropagation::Stop;
                }

                for (node_id, rect) in panel_rects {
                    if !rect.contains(pos) {
                        continue;
                    }

                    let tab_index = self
                        .root
                        .as_ref()
                        .and_then(|root| root.find_node(&node_id))
                        .and_then(DockNode::panel_ref)
                        .and_then(|panel| self.tab_index_at(panel, rect, pos));

                    if let Some(tab_index) = tab_index {
                        self.begin_pending_tab_drag(node_id, tab_index, pos);
                        return EventPropagation::Stop;
                    }
                }
            }
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let Some(pos) = event.pointer_position() else {
                    return EventPropagation::Continue;
                };
                if self.resizing_split.is_some() {
                    self.update_split_resize(pos);
                    return EventPropagation::Stop;
                }
                if self.dragging_panel.is_some() {
                    self.update_drag(pos);
                    return EventPropagation::Stop;
                }
                if self.pending_tab_drag.is_some() {
                    self.update_pending_tab_drag(pos);
                    return EventPropagation::Stop;
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click) =>
            {
                if self.resizing_split.is_some() {
                    self.end_split_resize();
                    return EventPropagation::Stop;
                }
                if self.dragging_panel.is_some() {
                    self.end_drag();
                    return EventPropagation::Stop;
                }
                if self.pending_tab_drag.take().is_some() {
                    return EventPropagation::Stop;
                }
            }
            _ => {}
        }
        EventPropagation::Continue
    }
}
