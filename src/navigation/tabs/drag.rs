//! 同组标签重排。移动只更新插入标记，释放时按原实例提交一次，取消不改顺序。
use super::*;
use crate::{ComponentId, EventCtx, KeyCode};

#[derive(Debug)]
pub(super) struct Drag {
    source: ComponentId,
    start: Point,
    active: bool,
    target: Option<usize>,
}

impl Tabs {
    pub(super) fn cancel_drag(&mut self, ctx: &mut EventCtx) {
        if self.drag.take().is_some() {
            ctx.release_pointer(self.id);
            ctx.request_redraw();
        }
    }

    pub(super) fn drag_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if event.is_primary_pointer_event(PointerPhase::Down) {
            let Some((index, close)) = self.hit_item(event) else {
                return false;
            };
            ctx.request_focus(self.id);
            if !close && let Some(start) = self.transform.event_point_to_local(event) {
                self.drag = Some(Drag {
                    source: self.tabs[index].instance_id(),
                    start,
                    active: false,
                    target: None,
                });
                ctx.capture_pointer(self.id);
            }
            return true;
        }
        let Some(state) = &self.drag else {
            return false;
        };
        if event.is_key_down(KeyCode::Escape)
            || event.is_pointer_event(PointerPhase::Leave)
            || matches!(event, UiEvent::Blur(blur) if blur.target_id == self.id.to_string())
        {
            self.cancel_drag(ctx);
            return true;
        }
        let click = event.is_primary_pointer_event(PointerPhase::Click);
        let release = click || event.is_primary_pointer_event(PointerPhase::Up);
        if !release && !event.is_pointer_event(PointerPhase::Move) {
            return false;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            self.cancel_drag(ctx);
            return true;
        };
        let source = state.source;
        // 与平台点击的 4 DIP 容差一致，越界后返回起点也不变成点击。
        let active = state.active
            || (point.x - state.start.x)
                .abs()
                .max((point.y - state.start.y).abs())
                > 4.;
        let target = self.hit_item(event).map(|(i, _)| i);
        if !release {
            if let Some(drag) = &mut self.drag {
                drag.active = active;
                drag.target = target;
            }
            if active {
                ctx.request_redraw();
            }
            return true;
        }
        self.cancel_drag(ctx);
        let Some(to) = target else {
            return true;
        };
        let Some(from) = self
            .tabs
            .iter()
            .position(|tab| tab.instance_id() == source && !tab.disabled)
        else {
            return true;
        };
        if !active {
            return !click || to != from || self.hit_item(event).is_some_and(|(_, close)| close);
        }
        if from != to {
            let item = self.tabs.remove(from);
            self.tabs.insert(to, item);
            self.hovered_tab = None;
            self.hovered_close = None;
            self.reveal_active = true;
        }
        true
    }

    pub(super) fn paint_drag(&self, ctx: &mut UIRenderContext, layout: &geometry::TabLayout) {
        let Some(drag) = self.drag.as_ref().filter(|drag| drag.active) else {
            return;
        };
        let Some(to) = drag.target else {
            return;
        };
        let Some((_, rect)) = layout.items.get(to) else {
            return;
        };
        let Some(from) = layout.items.iter().position(|(id, _)| *id == drag.source) else {
            return;
        };
        if from == to {
            return;
        }
        let marker = if self.vertical() {
            Rect::new(
                rect.x,
                if to > from {
                    rect.bottom() - 2.
                } else {
                    rect.y
                },
                rect.width,
                2.,
            )
        } else {
            Rect::new(
                if to > from { rect.right() - 2. } else { rect.x },
                rect.y,
                2.,
                rect.height,
            )
        };
        ctx.fill_rounded_rect(
            marker,
            marker.width,
            marker.height,
            0.,
            ctx.theme.colors.primary,
        );
    }
}
