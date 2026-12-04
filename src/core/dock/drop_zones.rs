//! Dock原拖放提示区域几何与候选，布局/序列化身份保持不变。
use super::*;
impl DockLayout {
    pub(super) fn edge_drop_depth(axis: f32) -> f32 {
        (axis * 0.24).clamp(72.0, 260.0).min(axis)
    }

    pub(super) fn point_in_expanded_bounds(&self, point: Point) -> bool {
        point.x >= self.bounds.x - DOCK_EDGE_DROP_MARGIN
            && point.x <= self.bounds.right() + DOCK_EDGE_DROP_MARGIN
            && point.y >= self.bounds.y - DOCK_EDGE_DROP_MARGIN
            && point.y <= self.bounds.bottom() + DOCK_EDGE_DROP_MARGIN
    }

    pub(super) fn push_root_edge_drop_zone(&mut self, mouse_pos: Point) -> bool {
        if self.root.is_none()
            || self.bounds.width <= 0.0
            || self.bounds.height <= 0.0
            || !self.point_in_expanded_bounds(mouse_pos)
        {
            return false;
        }

        let mut best: Option<(DockDirection, f32)> = None;
        let mut consider = |direction: DockDirection, distance: f32| {
            if distance > DOCK_EDGE_DROP_MARGIN {
                return;
            }
            match best {
                Some((_, best_distance)) if best_distance <= distance => {}
                _ => best = Some((direction, distance)),
            }
        };

        if mouse_pos.y >= self.bounds.y - DOCK_EDGE_DROP_MARGIN
            && mouse_pos.y <= self.bounds.bottom() + DOCK_EDGE_DROP_MARGIN
        {
            consider(DockDirection::Left, (mouse_pos.x - self.bounds.x).abs());
            consider(
                DockDirection::Right,
                (mouse_pos.x - self.bounds.right()).abs(),
            );
        }

        if mouse_pos.x >= self.bounds.x - DOCK_EDGE_DROP_MARGIN
            && mouse_pos.x <= self.bounds.right() + DOCK_EDGE_DROP_MARGIN
        {
            consider(DockDirection::Top, (mouse_pos.y - self.bounds.y).abs());
            consider(
                DockDirection::Bottom,
                (mouse_pos.y - self.bounds.bottom()).abs(),
            );
        }

        let Some((direction, _)) = best else {
            return false;
        };

        match self.new_container_intent(direction) {
            Some(DockContainerIntent::Existing(id)) => {
                return self.push_existing_container_zone(id);
            }
            Some(DockContainerIntent::Create(_)) => {}
            None => return false,
        }
        let rect = match direction {
            DockDirection::Left => Rect::new(
                self.bounds.x,
                self.bounds.y,
                Self::edge_drop_depth(self.bounds.width),
                self.bounds.height,
            ),
            DockDirection::Right => {
                let width = Self::edge_drop_depth(self.bounds.width);
                Rect::new(
                    self.bounds.right() - width,
                    self.bounds.y,
                    width,
                    self.bounds.height,
                )
            }
            DockDirection::Top => Rect::new(
                self.bounds.x,
                self.bounds.y,
                self.bounds.width,
                Self::edge_drop_depth(self.bounds.height),
            ),
            DockDirection::Bottom => {
                let height = Self::edge_drop_depth(self.bounds.height);
                Rect::new(
                    self.bounds.x,
                    self.bounds.bottom() - height,
                    self.bounds.width,
                    height,
                )
            }
            DockDirection::Center => return false,
        };

        let mut zone = DockZone::new(
            Self::zone_indicator_rect(self.bounds, direction),
            direction,
            DOCK_ROOT_EDGE_TARGET.to_string(),
        )
        .with_preview_rect(rect);
        zone.highlight = true;
        self.drop_zones.push(zone);
        true
    }

    pub(super) fn zone_indicator_rect(rect: Rect, direction: DockDirection) -> Rect {
        let size = (rect.width.min(rect.height) * 0.12 + 22.0).clamp(42.0, 58.0);
        let center = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let offset = size * 0.92;
        let (x, y) = match direction {
            DockDirection::Left => (center.x - offset - size / 2.0, center.y - size / 2.0),
            DockDirection::Right => (center.x + offset - size / 2.0, center.y - size / 2.0),
            DockDirection::Top => (center.x - size / 2.0, center.y - offset - size / 2.0),
            DockDirection::Bottom => (center.x - size / 2.0, center.y + offset - size / 2.0),
            DockDirection::Center => (center.x - size / 2.0, center.y - size / 2.0),
        };
        Rect::new(x, y, size, size)
    }

    pub(super) fn direction_preview_rect(rect: Rect, direction: DockDirection) -> Rect {
        match direction {
            DockDirection::Left => Rect::new(rect.x, rect.y, rect.width * 0.36, rect.height),
            DockDirection::Right => Rect::new(
                rect.x + rect.width * 0.64,
                rect.y,
                rect.width * 0.36,
                rect.height,
            ),
            DockDirection::Top => Rect::new(rect.x, rect.y, rect.width, rect.height * 0.36),
            DockDirection::Bottom => Rect::new(
                rect.x,
                rect.y + rect.height * 0.64,
                rect.width,
                rect.height * 0.36,
            ),
            DockDirection::Center => rect,
        }
    }

    pub(super) fn push_panel_drop_zones(&mut self, node_id: String, rect: Rect, mouse_pos: Point) {
        for direction in [
            DockDirection::Left,
            DockDirection::Right,
            DockDirection::Top,
            DockDirection::Bottom,
            DockDirection::Center,
        ] {
            let mut zone = DockZone::new(
                Self::zone_indicator_rect(rect, direction),
                direction,
                node_id.clone(),
            )
            .with_preview_rect(Self::direction_preview_rect(rect, direction));
            zone.highlight = zone.contains(mouse_pos);
            self.drop_zones.push(zone);
        }
    }

    /// 生成停靠区域
    pub(super) fn generate_drop_zones(&mut self, mouse_pos: Point) {
        self.reconcile_preview_point(mouse_pos);
        self.drop_zones.clear();
        if self.bounds.width > 0.01
            && self.bounds.height > 0.01
            && self.push_merge_container_zone(mouse_pos)
        {
            return;
        }

        // 标题栏是直接合并/排序目标，不能被窗口顶边分割目标抢走。
        if let Some((id, rect)) = self.panel_hit(mouse_pos)
            && mouse_pos.y < rect.y + DOCK_TAB_BAR_HEIGHT
        {
            let mut zone = DockZone::new(
                Rect::new(rect.x, rect.y, rect.width, DOCK_TAB_BAR_HEIGHT),
                DockDirection::Center,
                id,
            )
            .with_preview_rect(rect);
            zone.highlight = true;
            self.drop_zones.push(zone);
            return;
        }

        if self.push_root_edge_drop_zone(mouse_pos) {
            return;
        }

        if let Some((node_id, rect)) = self.panel_hit(mouse_pos) {
            self.push_panel_drop_zones(node_id, rect, mouse_pos);
            return;
        }

        // 找到鼠标悬停的节点
        let hovered = self
            .node_rects
            .iter()
            .find(|(_, rect)| rect.contains(mouse_pos))
            .map(|(node_id, rect)| (node_id.clone(), *rect));
        if let Some((node_id, rect)) = hovered {
            self.push_panel_drop_zones(node_id, rect, mouse_pos);
        }
    }
}
