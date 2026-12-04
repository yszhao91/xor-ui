//! ScrollView与属性表共享垂直滚动条几何；不持有第二份滚动位置。
use crate::core::Rect;

#[derive(Debug, Clone, Copy)]
pub(crate) struct VerticalScrollMetrics {
    pub track: Rect,
    pub thumb: Rect,
    pub max_offset: f32,
}

impl VerticalScrollMetrics {
    pub fn new(track: Rect, content_height: f32, offset: f32) -> Option<Self> {
        if track.height <= 0.0 || track.width <= 0.0 || content_height <= track.height {
            return None;
        }
        let height = (track.height * track.height / content_height)
            .max(20.0)
            .min(track.height);
        let max_offset = content_height - track.height;
        let y = track.y + offset.clamp(0.0, max_offset) / max_offset * (track.height - height);
        Some(Self {
            track,
            thumb: Rect::new(track.x, y, track.width, height),
            max_offset,
        })
    }

    pub fn offset_after_drag(self, start_offset: f32, delta_y: f32) -> f32 {
        let travel = self.track.height - self.thumb.height;
        if travel <= 0.0 {
            return start_offset.clamp(0.0, self.max_offset);
        }
        (start_offset + delta_y / travel * self.max_offset).clamp(0.0, self.max_offset)
    }
}
