//! 组件树遍历、捕获路由与通用命中辅助。

use super::super::component::{Component, EventPropagation, FocusRegistration};
use super::super::focus::ComponentId;
use super::super::interaction::UiEvent;
use super::super::renderer::{Point, Rect};
use super::context::EventCtx;

/// 同一 Runtime 时间沿已有子树推进一次；控件只处理自身状态，不增加注册表。
pub(super) fn advance_component_animations(
    component: &mut dyn Component,
    now: web_time::Instant,
) -> bool {
    let mut redraw = component.advance_animation(now);
    component.visit_children_mut(&mut |child| {
        redraw |= advance_component_animations(child, now);
    });
    redraw
}

pub(super) fn reconcile_component(
    component: &mut dyn Component,
    ctx: &mut EventCtx,
    focusables: &mut Vec<(ComponentId, Option<usize>)>,
    pending_capture: &mut Option<ComponentId>,
) {
    if let Some(FocusRegistration { id, tab_index }) = component.focus_registration() {
        focusables.push((id, tab_index));
    }
    if pending_capture.is_some() && component.pointer_capture_registration() == *pending_capture {
        *pending_capture = None;
    }
    component.visit_children_mut(&mut |child| {
        reconcile_component(child, ctx, focusables, pending_capture)
    });
    // 子组件先同步覆盖层，再让父组件观察关闭结果并同步业务模型。
    component.reconcile_runtime_state(ctx);
}

pub(super) fn cancel_component_interactions(component: &mut dyn Component, ctx: &mut EventCtx) {
    component.cancel_pointer_interaction(ctx);
    component.visit_children_mut(&mut |child| cancel_component_interactions(child, ctx));
}

pub(super) fn dispatch_to_component(
    component: &mut dyn Component,
    target: ComponentId,
    ctx: &mut EventCtx,
    event: &UiEvent,
) -> Option<EventPropagation> {
    if component.pointer_capture_registration() == Some(target) {
        return Some(component.handle_event(ctx, event));
    }

    let mut result = None;
    component.visit_children_mut(&mut |child| {
        if result.is_none() {
            result = dispatch_to_component(child, target, ctx, event);
        }
    });
    result.map(|propagation| {
        component.handle_captured_descendant_event(ctx, target, event, propagation)
    })
}

pub(super) fn contains(bounds: Rect, point: Point) -> bool {
    point.x >= bounds.x
        && point.x <= bounds.x + bounds.width
        && point.y >= bounds.y
        && point.y <= bounds.y + bounds.height
}

/// 沿原可见组件树寻找本次原Overlay owner；不依赖焦点/捕获资格，不另建注册表。
pub(super) fn observe_consumed_overlay_down(
    component: &mut dyn Component,
    owner: ComponentId,
    event: &UiEvent,
) -> bool {
    if event.pointer_phase() != Some(super::super::interaction::PointerPhase::Down) {
        return false;
    }
    if component.observe_consumed_overlay_down(owner, event) {
        return true;
    }
    let mut found = false;
    component.visit_children_mut(&mut |child| {
        if !found {
            found = observe_consumed_overlay_down(child, owner, event);
        }
    });
    found
}
