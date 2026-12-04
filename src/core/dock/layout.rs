//! Dock 树的几何布局与分割条交互。

use super::*;

impl DockLayout {
    pub(super) fn compute_layout(&mut self) {
        #[cfg(test)]
        render_cost_tests::record_compute();
        // 最大化目标移出最后Tab后不能使其它组也失去布局资格。
        if self.maximized_panel.as_deref().is_some_and(|id| {
            !self
                .root
                .as_ref()
                .and_then(|root| root.find_node(id))
                .and_then(DockNode::panel_ref)
                .is_some_and(|panel| panel.has_geometry())
        }) {
            self.maximized_panel = None;
        }
        self.node_rects.clear();
        self.split_handles.clear();
        let bounds = self.bounds;
        if let Some(root) = self.root.clone() {
            self.layout_node(&root, bounds);
        }
    }

    fn layout_node(&mut self, node: &DockNode, rect: Rect) {
        if !self.node_is_visible(node) {
            return;
        }
        self.node_rects.insert(node.get_id().to_string(), rect);

        match node {
            DockNode::Split {
                id,
                direction,
                ratio,
                first,
                second,
            } => {
                if !self.node_is_visible(first) {
                    self.layout_node(second, rect);
                    return;
                }
                if !self.node_is_visible(second) {
                    self.layout_node(first, rect);
                    return;
                }
                let (first_rect, second_rect) = match direction {
                    SplitDirection::Horizontal => {
                        let split_x = rect.x + rect.width * ratio;
                        self.split_handles.insert(
                            id.clone(),
                            SplitHandle {
                                rect: Rect::new(
                                    split_x - DOCK_SPLIT_HANDLE_SIZE / 2.0,
                                    rect.y,
                                    DOCK_SPLIT_HANDLE_SIZE,
                                    rect.height,
                                ),
                                direction: *direction,
                                bounds: rect,
                            },
                        );
                        (
                            Rect::new(
                                rect.x,
                                rect.y,
                                (rect.width * ratio - DOCK_SPLIT_GAP / 2.0).max(0.0),
                                rect.height,
                            ),
                            Rect::new(
                                split_x + DOCK_SPLIT_GAP / 2.0,
                                rect.y,
                                (rect.width * (1.0 - ratio) - DOCK_SPLIT_GAP / 2.0).max(0.0),
                                rect.height,
                            ),
                        )
                    }
                    SplitDirection::Vertical => {
                        let split_y = rect.y + rect.height * ratio;
                        self.split_handles.insert(
                            id.clone(),
                            SplitHandle {
                                rect: Rect::new(
                                    rect.x,
                                    split_y - DOCK_SPLIT_HANDLE_SIZE / 2.0,
                                    rect.width,
                                    DOCK_SPLIT_HANDLE_SIZE,
                                ),
                                direction: *direction,
                                bounds: rect,
                            },
                        );
                        (
                            Rect::new(
                                rect.x,
                                rect.y,
                                rect.width,
                                (rect.height * ratio - DOCK_SPLIT_GAP / 2.0).max(0.0),
                            ),
                            Rect::new(
                                rect.x,
                                split_y + DOCK_SPLIT_GAP / 2.0,
                                rect.width,
                                (rect.height * (1.0 - ratio) - DOCK_SPLIT_GAP / 2.0).max(0.0),
                            ),
                        )
                    }
                };
                self.layout_node(first, first_rect);
                self.layout_node(second, second_rect);
            }
            DockNode::Panel { .. } => {}
        }
    }

    pub(super) fn panel_hit(&self, point: Point) -> Option<(String, Rect)> {
        self.get_panel_rects()
            .into_iter()
            .find(|(_, rect)| rect.contains(point))
    }

    pub(super) fn split_handle_at(&self, point: Point) -> Option<(String, SplitHandle)> {
        self.split_handles
            .iter()
            .filter(|(_, handle)| handle.rect.contains(point))
            .min_by(|(_, a), (_, b)| {
                let a_area = a.rect.width * a.rect.height;
                let b_area = b.rect.width * b.rect.height;
                a_area
                    .partial_cmp(&b_area)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(id, handle)| (id.clone(), *handle))
    }

    fn clamp_split_ratio(direction: SplitDirection, bounds: Rect, ratio: f32) -> f32 {
        let axis = match direction {
            SplitDirection::Horizontal => bounds.width,
            SplitDirection::Vertical => bounds.height,
        };
        let min_ratio = if axis > 0.0 {
            (DOCK_MIN_PANE_SIZE / axis).min(0.45)
        } else {
            0.45
        };
        ratio.clamp(min_ratio, 1.0 - min_ratio)
    }

    fn ratio_for_point(direction: SplitDirection, bounds: Rect, point: Point) -> f32 {
        match direction {
            SplitDirection::Horizontal if bounds.width > 0.0 => (point.x - bounds.x) / bounds.width,
            SplitDirection::Vertical if bounds.height > 0.0 => (point.y - bounds.y) / bounds.height,
            _ => 0.5,
        }
    }

    fn set_split_ratio(&mut self, split_id: &str, ratio: f32) -> bool {
        let Some(root) = self.root.as_mut() else {
            return false;
        };
        Self::set_split_ratio_in_node(root, split_id, ratio)
    }

    fn set_split_ratio_in_node(node: &mut DockNode, split_id: &str, ratio: f32) -> bool {
        match node {
            DockNode::Split {
                id,
                ratio: node_ratio,
                first,
                second,
                ..
            } => {
                if id == split_id {
                    *node_ratio = ratio;
                    true
                } else {
                    Self::set_split_ratio_in_node(first, split_id, ratio)
                        || Self::set_split_ratio_in_node(second, split_id, ratio)
                }
            }
            DockNode::Panel { .. } => false,
        }
    }

    pub(super) fn split_ratio_in_node(node: &DockNode, split_id: &str) -> Option<f32> {
        match node {
            DockNode::Split {
                id,
                ratio,
                first,
                second,
                ..
            } => {
                if id == split_id {
                    Some(*ratio)
                } else {
                    Self::split_ratio_in_node(first, split_id)
                        .or_else(|| Self::split_ratio_in_node(second, split_id))
                }
            }
            DockNode::Panel { .. } => None,
        }
    }

    pub(super) fn begin_split_resize(&mut self, split_id: String, handle: SplitHandle) {
        self.dragging_panel = None;
        self.pending_tab_drag = None;
        self.drop_zones.clear();
        self.resizing_split = Some(ResizingSplit {
            node_id: split_id,
            direction: handle.direction,
            bounds: handle.bounds,
        });
    }

    pub(super) fn update_split_resize(&mut self, point: Point) {
        let Some(resizing) = self.resizing_split.clone() else {
            return;
        };
        let ratio = Self::ratio_for_point(resizing.direction, resizing.bounds, point);
        let ratio = Self::clamp_split_ratio(resizing.direction, resizing.bounds, ratio);
        if self.set_split_ratio(&resizing.node_id, ratio) {
            self.compute_layout();
        }
    }

    pub(super) fn end_split_resize(&mut self) {
        self.resizing_split = None;
    }
}

#[cfg(test)]
#[path = "layout/render_cost_tests.rs"]
mod render_cost_tests;
