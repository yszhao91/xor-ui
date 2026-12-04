//! 属性正文的可见滚动条；命中、页跳和拖动使用同一几何。
use super::*;
use crate::layout::scrollbar::VerticalScrollMetrics;

pub(super) const GUTTER: f32 = 12.0;

impl PropertyGrid {
    pub(super) fn scrollbar_metrics(&self) -> Option<VerticalScrollMetrics> {
        VerticalScrollMetrics::new(
            Rect::new((self.size.0 - GUTTER).max(0.0), 0.0, GUTTER, self.size.1),
            self.content_height(),
            self.scroll_offset,
        )
    }

    pub(super) fn render_scrollbar(&self, ctx: &mut UIRenderContext) {
        let Some(metrics) = self.scrollbar_metrics() else {
            return;
        };
        let theme = &ctx.theme;
        let track_color = theme.colors.bg_base;
        let thumb_color = if self.scrollbar_drag.is_some() {
            theme.colors.primary
        } else {
            theme.colors.text_tertiary
        };
        let track = metrics.track;
        ctx.fill_rounded_rect(track, track.width, track.height, 0.0, track_color);
        let thumb = Rect::new(
            metrics.thumb.x + 3.0,
            metrics.thumb.y,
            6.0,
            metrics.thumb.height,
        );
        ctx.fill_rounded_rect(thumb, thumb.width, thumb.height, 3.0, thumb_color);
    }

    pub(super) fn handle_scrollbar_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if let Some((start_y, start_offset)) = self.scrollbar_drag {
            if event.is_pointer_event(PointerPhase::Move) {
                if let Some(local) = self.transform.event_point_to_local(event)
                    && let Some(metrics) = self.scrollbar_metrics()
                {
                    self.scroll_offset = metrics.offset_after_drag(start_offset, local.y - start_y);
                    ctx.request_redraw();
                }
                return true;
            }
            if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_))
            {
                self.scrollbar_drag = None;
                ctx.release_pointer(self.id);
                ctx.request_redraw();
                return true;
            }
        }
        let Some(local) = self.transform.event_point_to_local(event) else {
            return false;
        };
        let Some(metrics) = self.scrollbar_metrics() else {
            return false;
        };
        if !metrics.track.contains(local) {
            return false;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.edit = None;
            self.pressed_target = None;
            self.hovered_target = None;
            ctx.request_focus(self.id);
            if metrics.thumb.contains(local) {
                self.scrollbar_drag = Some((local.y, self.scroll_offset));
                ctx.capture_pointer(self.id);
            } else {
                self.scroll_offset += if local.y < metrics.thumb.y {
                    -self.size.1
                } else {
                    self.size.1
                };
                self.clamp_scroll();
            }
            ctx.request_redraw();
        }
        event.is_pointer_event(PointerPhase::Move)
            || event.is_primary_pointer_event(PointerPhase::Down)
            || event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
    }
}
