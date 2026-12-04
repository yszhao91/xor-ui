//! popover_geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Popover {
    pub(super) fn trigger_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    pub(super) fn popup_size(&self) -> (f32, f32) {
        let title_height = if self.config.title.is_some() {
            TITLE_HEIGHT
        } else {
            0.0
        };
        let content_lines = self.config.content.lines().count().max(1) as f32;
        let content_height = content_lines * 18.0 + PADDING_Y * 2.0;
        (
            self.popup_width,
            (title_height + content_height).max(MIN_POPUP_HEIGHT),
        )
    }

    pub(super) fn popup_rect(&self) -> Rect {
        popup_rect_for(
            self.trigger_rect(),
            self.popup_size(),
            self.config.placement,
        )
    }

    pub(super) fn arrow_rect(&self, popup: Rect) -> Rect {
        arrow_rect_for(self.trigger_rect(), popup, self.config.placement)
    }

    pub(super) fn is_inside_interactive_area(&self, point: Point) -> bool {
        self.trigger_rect().contains(point) || (self.open && self.popup_rect().contains(point))
    }

    pub(super) fn matches_focus_target(&self, focus: &FocusEvent) -> bool {
        self.id.is_empty() || self.id == focus.target_id
    }

    pub(super) fn matches_blur_target(&self, blur: &BlurEvent) -> bool {
        self.id.is_empty() || self.id == blur.target_id
    }

    pub(super) fn overlay_bounds(&self) -> Rect {
        self.transform
            .local_rect_to_world(union_rect(self.trigger_rect(), self.popup_rect()))
    }
}
