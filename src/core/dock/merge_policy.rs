//! 合并型视图容器由宿主声明；预览与实际插入共享政策，普通Dock不受影响。
use super::*;
pub(super) type DockMergeOnlyPolicy = Arc<dyn Fn(DockPanelRef<'_>) -> bool + Send + Sync>;

impl DockLayout {
    /// 声明只接纳Tab合并的容器，例如工作台Sidebar；仍复用同一原停靠树。
    pub fn with_panel_merge_policy(
        mut self,
        policy: impl Fn(DockPanelRef<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.merge_only_policy = Some(Arc::new(policy));
        self
    }

    pub(super) fn panel_merges_only(&self, id: &str) -> bool {
        let Some(root) = self.root.as_ref() else {
            return false;
        };
        let Some(panel) = root.find_node(id).and_then(DockNode::panel_ref) else {
            return false;
        };
        self.merge_only_policy
            .as_ref()
            .is_some_and(|policy| policy(panel))
    }

    pub(super) fn insertion_direction(&self, id: &str, requested: DockDirection) -> DockDirection {
        if self.panel_merges_only(id) {
            DockDirection::Center
        } else {
            requested
        }
    }

    pub(super) fn push_merge_container_zone(&mut self, point: Point) -> bool {
        if !self.point_in_expanded_bounds(point) {
            return false;
        }
        // Activity Bar位于Dock边界外，向容器边缘投影，不能意外新建根分栏。
        let projected = Point::new(
            point.x.clamp(self.bounds.x, self.bounds.right() - 0.01),
            point.y.clamp(self.bounds.y, self.bounds.bottom() - 0.01),
        );
        let Some((id, rect)) = self.panel_hit(projected) else {
            return false;
        };
        if !self.panel_merges_only(&id) {
            return false;
        }
        let mut zone = DockZone::new(rect, DockDirection::Center, id).with_preview_rect(rect);
        zone.highlight = true;
        self.drop_zones.push(zone);
        true
    }
}
