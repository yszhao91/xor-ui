//! confirmation_geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Popconfirm {
    pub(super) fn trigger_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    pub(super) fn popover_placement(&self) -> PopoverPlacement {
        match self.placement {
            PopconfirmPlacement::Top => PopoverPlacement::Top,
            PopconfirmPlacement::Left => PopoverPlacement::Left,
            PopconfirmPlacement::Right => PopoverPlacement::Right,
            PopconfirmPlacement::Bottom => PopoverPlacement::Bottom,
        }
    }

    pub(super) fn popup_size(&self) -> (f32, f32) {
        (260.0, 116.0)
    }

    pub(super) fn popup_rect(&self) -> Rect {
        popup_rect_for(
            self.trigger_rect(),
            self.popup_size(),
            self.popover_placement(),
        )
    }

    pub(super) fn arrow_rect(&self, popup: Rect) -> Rect {
        arrow_rect_for(self.trigger_rect(), popup, self.popover_placement())
    }

    pub(super) fn cancel_rect(&self) -> Rect {
        let popup = self.popup_rect();
        Rect::new(
            popup.right() - PADDING_X - 132.0,
            popup.bottom() - PADDING_Y - BUTTON_HEIGHT,
            64.0,
            BUTTON_HEIGHT,
        )
    }

    pub(super) fn ok_rect(&self) -> Rect {
        let cancel = self.cancel_rect();
        Rect::new(cancel.right() + BUTTON_GAP, cancel.y, 60.0, BUTTON_HEIGHT)
    }

    pub(super) fn has_popup_content(&self) -> bool {
        !self.title.is_empty()
    }

    pub(super) fn overlay_bounds(&self) -> Rect {
        self.transform
            .local_rect_to_world(union_rect(self.trigger_rect(), self.popup_rect()))
    }
}
