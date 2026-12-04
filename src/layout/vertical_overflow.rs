//! 有界布局容器共享的垂直溢出行为；偏移、绘制、命中与捕获共用同一状态。
use super::scrollbar::VerticalScrollMetrics;
use crate::core::{
    ComponentId, ComponentTransform, EventCtx, KeyCode, Overflow, PointerPhase, Rect, Transform2D,
    UIRenderContext, UiEvent, WheelType,
};

pub(super) const GUTTER: f32 = 12.0;

pub(super) struct VerticalOverflow {
    pub id: ComponentId,
    pub offset: f32,
    viewport: Rect,
    height: f32,
    enabled: bool,
    drag: Option<(f32, f32)>,
}

impl Default for VerticalOverflow {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            offset: 0.0,
            viewport: Rect::new(0.0, 0.0, 0.0, 0.0),
            height: 0.0,
            enabled: true,
            drag: None,
        }
    }
}

impl VerticalOverflow {
    pub fn configure(&mut self, overflow: Overflow, viewport: Rect, bottom: f32) {
        self.viewport = viewport;
        self.enabled = matches!(overflow, Overflow::Auto | Overflow::Scroll);
        self.height = (bottom - viewport.y).max(0.0);
        self.offset = if self.enabled {
            self.offset
                .clamp(0.0, (self.height - viewport.height).max(0.0))
        } else {
            0.0
        };
    }

    pub fn metrics(&self) -> Option<VerticalScrollMetrics> {
        self.enabled
            .then(|| {
                VerticalScrollMetrics::new(
                    Rect::new(
                        self.viewport.x + (self.viewport.width - GUTTER).max(0.0),
                        self.viewport.y,
                        GUTTER.min(self.viewport.width),
                        self.viewport.height,
                    ),
                    self.height,
                    self.offset,
                )
            })
            .flatten()
    }

    pub fn content_viewport(&self) -> Rect {
        let mut viewport = self.viewport;
        if self.metrics().is_some() {
            viewport.width = (viewport.width - GUTTER).max(0.0);
        }
        viewport
    }

    pub fn world(&self, world: Transform2D) -> Transform2D {
        world * Transform2D::translate(0.0, -self.offset)
    }

    pub fn contains_event(&self, transform: &ComponentTransform, event: &UiEvent) -> bool {
        transform
            .event_point_to_local(event)
            .is_none_or(|point| self.content_viewport().contains(point))
    }

    pub fn render(&self, ctx: &mut UIRenderContext) {
        let Some(metrics) = self.metrics() else {
            return;
        };
        let track = metrics.track;
        let background = ctx.theme.colors.bg_base;
        let color = if self.drag.is_some() {
            ctx.theme.colors.primary
        } else {
            ctx.theme.colors.text_tertiary
        };
        ctx.fill_rounded_rect(track, track.width, track.height, 0.0, background);
        let thumb = Rect::new(
            track.x + 3.0,
            metrics.thumb.y,
            (track.width - 6.0).max(1.0),
            metrics.thumb.height,
        );
        ctx.fill_rounded_rect(thumb, thumb.width, thumb.height, 3.0, color);
    }

    pub fn cancel(&mut self, ctx: &mut EventCtx) {
        if self.drag.take().is_some() {
            ctx.release_pointer(self.id);
            ctx.request_redraw();
        }
    }

    /// 滚动条优先于正文；滚轮由宿主在内层子容器处理之后调用，保留嵌套滚动。
    pub fn handle_bar(
        &mut self,
        transform: &ComponentTransform,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if let Some((start_y, start_offset)) = self.drag {
            if event.is_pointer_event(PointerPhase::Move) {
                if let Some(local) = transform.event_point_to_local(event)
                    && let Some(metrics) = self.metrics()
                {
                    self.offset = metrics.offset_after_drag(start_offset, local.y - start_y);
                    ctx.request_redraw();
                }
                return true;
            }
            if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_key_down(KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_))
            {
                self.cancel(ctx);
                return true;
            }
        }
        let Some(local) = transform.event_point_to_local(event) else {
            return false;
        };
        let Some(metrics) = self.metrics() else {
            return false;
        };
        if !metrics.track.contains(local) {
            return false;
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            // 操作滚动条保留当前编辑焦点，避免 Runtime 自动 Blur 立即撤销刚建立的捕获。
            if let Some(focused) = ctx.focused() {
                ctx.request_focus(focused);
            }
            if metrics.thumb.contains(local) {
                self.drag = Some((local.y, self.offset));
                ctx.capture_pointer(self.id);
            } else {
                self.offset = (self.offset
                    + if local.y < metrics.thumb.y {
                        -metrics.track.height
                    } else {
                        metrics.track.height
                    })
                .clamp(0.0, metrics.max_offset);
            }
            ctx.request_redraw();
        }
        event.is_pointer_event(PointerPhase::Move)
            || event.is_primary_pointer_event(PointerPhase::Down)
            || event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
    }

    pub fn handle_wheel(
        &mut self,
        transform: &ComponentTransform,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let UiEvent::Wheel(wheel) = event else {
            return false;
        };
        let Some(local) = transform.event_point_to_local(event) else {
            return false;
        };
        let Some(metrics) = self.metrics() else {
            return false;
        };
        if !self.viewport.contains(local) {
            return false;
        }
        let delta = match wheel.wheel_type {
            WheelType::Pixel => wheel.delta_y,
            WheelType::Line => wheel.delta_y * 40.0,
            WheelType::Page => wheel.delta_y * self.viewport.height,
        };
        let next = (self.offset - delta).clamp(0.0, metrics.max_offset);
        if next == self.offset {
            return false;
        }
        self.offset = next;
        ctx.request_redraw();
        true
    }
}
