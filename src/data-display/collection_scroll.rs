//! 集合视口共用的可见滚动条与捕获交互，位置由各集合原状态持有。
use crate::core::component::ComponentTransform;
use crate::core::{
    ComponentId, EventCtx, KeyCode, PointerPhase, Rect, UIRenderContext, UiEvent, WheelType,
};
use crate::layout::scrollbar::VerticalScrollMetrics;

/// 本次事件的只读视口几何，滚动位置仍由原集合单独持有。
#[derive(Debug, Clone, Copy)]
pub(crate) struct CollectionViewport {
    pub bounds: Rect,
    pub content_height: f32,
    pub wheel_step: f32,
}

#[derive(Debug)]
pub(crate) struct CollectionScrollbar {
    pub id: ComponentId,
    drag: Option<(f32, f32)>,
}
// 克隆控件不能把旧指针捕获和焦点身份带到另一棵子树。
impl Clone for CollectionScrollbar {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl Default for CollectionScrollbar {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            drag: None,
        }
    }
}
impl CollectionScrollbar {
    pub fn metrics(bounds: Rect, content: f32, offset: f32) -> Option<VerticalScrollMetrics> {
        VerticalScrollMetrics::new(
            Rect::new(
                (bounds.right() - 10.0).max(bounds.x),
                bounds.y,
                10.0_f32.min(bounds.width),
                bounds.height,
            ),
            content,
            offset,
        )
    }
    pub fn paint(ctx: &mut UIRenderContext, metrics: Option<VerticalScrollMetrics>) {
        if let Some(m) = metrics {
            ctx.fill_rounded_rect(
                m.track,
                m.track.width,
                m.track.height,
                4.0,
                ctx.theme.colors.bg_layout,
            );
            let thumb = Rect::new(
                m.thumb.x + 2.0,
                m.thumb.y,
                (m.thumb.width - 4.0).max(0.0),
                m.thumb.height,
            );
            ctx.fill_rounded_rect(
                thumb,
                thumb.width,
                thumb.height,
                3.0,
                ctx.theme.colors.text_tertiary,
            );
        }
    }
    pub fn cancel(&mut self, ctx: &mut EventCtx) {
        self.drag = None;
        ctx.release_pointer(self.id);
    }
    pub fn handle(
        &mut self,
        transform: &ComponentTransform,
        viewport: CollectionViewport,
        offset: &mut f32,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let CollectionViewport {
            bounds,
            content_height: content,
            wheel_step: step,
        } = viewport;
        let max = (content - bounds.height).max(0.0);
        *offset = offset.clamp(0.0, max);
        if self.drag.is_some()
            && (event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_)))
        {
            self.cancel(ctx);
            ctx.request_redraw();
            return true;
        }
        let metrics = Self::metrics(bounds, content, *offset);
        if self.drag.is_some() && metrics.is_none() {
            self.cancel(ctx);
            ctx.request_redraw();
            return true;
        }
        if let UiEvent::Wheel(w) = event {
            let Some(p) = transform.world_point_to_local(w.position) else {
                return false;
            };
            if !bounds.contains(p) || max <= 0.0 || w.delta_y == 0.0 {
                return false;
            }
            let unit = match w.wheel_type {
                WheelType::Line => step * 3.0,
                WheelType::Pixel => 1.0,
                WheelType::Page => bounds.height,
            };
            *offset = (*offset - w.delta_y * unit).clamp(0.0, max);
            ctx.request_redraw();
            return true;
        }
        let Some(p) = transform.event_point_to_local(event) else {
            return false;
        };
        let Some(m) = metrics else {
            return false;
        };
        if let Some((start_y, start_offset)) = self.drag
            && event.is_pointer_event(PointerPhase::Move)
        {
            *offset = m.offset_after_drag(start_offset, p.y - start_y);
            ctx.request_redraw();
            return true;
        }
        if !m.track.contains(p) {
            return false;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            // 仅滚动现有内容，不切换文字焦点；否则运行时随后发出的 Blur 会撤销新拖动。
            if let Some(focused) = ctx.focused() {
                ctx.request_focus(focused);
            }
            if m.thumb.contains(p) {
                self.drag = Some((p.y, *offset));
                ctx.capture_pointer(self.id);
            } else {
                *offset = (*offset
                    + if p.y < m.thumb.y {
                        -bounds.height
                    } else {
                        bounds.height
                    })
                .clamp(0.0, max);
            }
            ctx.request_redraw();
        }
        event.is_pointer_event(PointerPhase::Move)
            || event.is_primary_pointer_event(PointerPhase::Down)
            || event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
    }
}
