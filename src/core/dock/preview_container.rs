//! 隐藏/空容器预览资格只活在原拖动手势中；几何仍由同一原树计算。
use super::*;
impl DockLayout {
    pub(super) fn preview_container_id(&self) -> Option<&str> {
        self.external_drag_preview
            .as_ref()
            .and_then(|drag| drag.preview_container.as_deref())
            .or_else(|| {
                self.dragging_panel
                    .as_ref()
                    .and_then(|drag| drag.preview_container.as_deref())
            })
    }
    pub(super) fn set_preview_container(&mut self, id: Option<String>) {
        let changed = self.preview_container_id() != id.as_deref();
        if let Some(drag) = self.external_drag_preview.as_mut() {
            drag.preview_container = id;
        } else if let Some(drag) = self.dragging_panel.as_mut() {
            drag.preview_container = id;
        }
        if changed {
            self.compute_layout();
        }
    }
    pub(super) fn clear_preview_qualification(&mut self) {
        self.set_preview_container(None);
    }
    /// 在同一真实预览区内移动无需反复折叠/重建布局；离开才清理资格。
    pub(super) fn reconcile_preview_point(&mut self, point: Point) {
        if self.bounds.width <= 0.01 || self.bounds.height <= 0.01 {
            self.clear_preview_qualification();
            return;
        }
        let retained = self
            .preview_container_id()
            .and_then(|id| self.panel_rect(id))
            .is_some_and(|rect| {
                let projected = Point::new(
                    point.x.clamp(self.bounds.x, self.bounds.right() - 0.01),
                    point.y.clamp(self.bounds.y, self.bounds.bottom() - 0.01),
                );
                self.point_in_expanded_bounds(point) && rect.contains(projected)
            });
        if !retained {
            self.clear_preview_qualification();
        }
    }
    pub(super) fn push_existing_container_zone(&mut self, id: String) -> bool {
        if self.panel(&id).is_none() {
            return false;
        }
        self.set_preview_container(Some(id.clone()));
        let Some(rect) = self.panel_rect(&id) else {
            return false;
        };
        let mut zone = DockZone::new(rect, DockDirection::Center, id).with_preview_rect(rect);
        zone.highlight = true;
        self.drop_zones.push(zone);
        true
    }
}
