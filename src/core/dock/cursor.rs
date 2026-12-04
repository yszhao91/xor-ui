//! Dock指针复用真实split_handle_at几何和原resizing_split状态，无第二拖动状态。
use super::*;
use crate::core::CursorIcon;
impl DockLayout {
    pub(super) fn direction_cursor(direction: SplitDirection) -> CursorIcon {
        match direction {
            SplitDirection::Horizontal => CursorIcon::ResizeHorizontal,
            SplitDirection::Vertical => CursorIcon::ResizeVertical,
        }
    }
    pub(super) fn resize_cursor_for_event(&self, event: &UiEvent) -> Option<CursorIcon> {
        if let Some(resize) = &self.resizing_split {
            return Some(Self::direction_cursor(resize.direction));
        }
        let point = event.pointer_position()?;
        self.split_handle_at(point)
            .map(|(_, handle)| Self::direction_cursor(handle.direction))
    }
    pub(super) fn local_pointer_event(&self, event: &UiEvent) -> Option<UiEvent> {
        if let UiEvent::Pointer(pointer) = event {
            let point = self.transform.event_point_to_local(event)?;
            let mut local = pointer.clone();
            local.x = point.x;
            local.y = point.y;
            Some(UiEvent::Pointer(local))
        } else {
            None
        }
    }
}
