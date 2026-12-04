//! 模态关闭/释放打开的原手势屏障；不持有组件、文档或平台输入副本。
use super::super::super::interaction::{PointerButton, PointerPhase, UiEvent, WindowEvent};
use super::super::{context::EventCtx, overlay::OverlaySpec};

#[derive(Default)]
pub(super) struct PointerBarrier {
    blocked: Option<(PointerButton, bool)>,
}

impl PointerBarrier {
    pub(super) fn begin(&mut self, event: &UiEvent) {
        self.blocked = event.pointer_button().map(|button| (button, false));
    }

    /// Up打开的阻挡层不能认领同手势尾Click；新Down仍沿原consume解除。
    pub(super) fn begin_opened_overlay(
        &mut self,
        event: &UiEvent,
        ctx: &EventCtx,
        active: &[OverlaySpec],
    ) {
        if event.is_primary_pointer_event(PointerPhase::Up)
            && ctx.overlays_to_open.iter().any(|opened| {
                opened.blocks_input_below
                    && !active.iter().any(|current| current.id == opened.id)
                    && !ctx.overlays_to_close.contains(&opened.id)
            })
        {
            // 本次已是释放；只挡尾终止事件，弹层的新hover仍可正常更新。
            self.blocked = event.pointer_button().map(|button| (button, true));
        }
    }

    pub(super) fn consume(&mut self, event: &UiEvent) -> bool {
        if matches!(event, UiEvent::Window(WindowEvent::Unfocused))
            || event.is_pointer_event(PointerPhase::Leave)
            || event.is_pointer_event(PointerPhase::Down)
        {
            self.blocked = None;
            return false;
        }
        let Some((button, released)) = self.blocked else {
            return false;
        };
        match event.pointer_phase() {
            Some(PointerPhase::Move) => !released,
            Some(PointerPhase::Up) if event.pointer_button() == Some(button) => {
                self.blocked = Some((button, true));
                true
            }
            Some(PointerPhase::Click | PointerPhase::DoubleClick)
                if event.pointer_button() == Some(button) =>
            {
                self.blocked = None;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{ComponentId, Point, Rect};

    fn ctx(spec: OverlaySpec) -> EventCtx {
        let mut ctx = EventCtx::new(None, None, Vec::new(), Vec::new());
        ctx.open_overlay(spec);
        ctx
    }
    fn spec() -> OverlaySpec {
        OverlaySpec::new(ComponentId::new_v4(), Rect::new(20., 20., 100., 100.))
    }

    #[test]
    fn only_new_blocking_overlay_opened_on_primary_up_owns_tail_and_new_down_recovers() {
        let point = Point::new(30., 30.);
        for repeated_up in [false, true] {
            let mut barrier = PointerBarrier::default();
            barrier.begin_opened_overlay(&UiEvent::pointer_up(point), &ctx(spec()), &[]);
            assert!(
                !barrier.consume(&UiEvent::pointer_move(point)),
                "已释放屏障不能冻结新弹层hover"
            );
            if repeated_up {
                assert!(barrier.consume(&UiEvent::pointer_up(point)));
            }
            assert!(
                barrier.consume(&UiEvent::pointer_click(point)),
                "新弹层不能接到原动作尾Click"
            );
            assert!(
                !barrier.consume(&UiEvent::pointer_click(point)),
                "屏障只认领一次尾Click"
            );
        }
        let mut barrier = PointerBarrier::default();
        barrier.begin_opened_overlay(&UiEvent::pointer_up(point), &ctx(spec()), &[]);
        assert!(
            !barrier.consume(&UiEvent::pointer_down(point)),
            "没有尾Click时新真正Down也必须恢复"
        );
        assert!(!barrier.consume(&UiEvent::pointer_click(point)));
    }

    #[test]
    fn visible_tooltip_existing_overlay_keyboard_or_click_open_never_arms_release_barrier() {
        let point = Point::new(30., 30.);
        let mut nonblocking = spec();
        nonblocking.blocks_input_below = false;
        let existing = spec();
        let closing = spec();
        let mut closing_ctx = ctx(closing.clone());
        closing_ctx.close_overlay(closing.id);
        for (event, context, active) in [
            (UiEvent::pointer_up(point), ctx(nonblocking), Vec::new()),
            (
                UiEvent::pointer_up(point),
                ctx(existing.clone()),
                vec![existing],
            ),
            (UiEvent::pointer_up(point), closing_ctx, Vec::new()),
            (
                UiEvent::key_down(crate::core::KeyCode::F1),
                ctx(spec()),
                Vec::new(),
            ),
            (UiEvent::pointer_click(point), ctx(spec()), Vec::new()),
        ] {
            let mut barrier = PointerBarrier::default();
            barrier.begin_opened_overlay(&event, &context, &active);
            assert!(
                !barrier.consume(&UiEvent::pointer_click(point)),
                "非原Up新开阻挡层不能误吞点击"
            );
        }
    }
}
