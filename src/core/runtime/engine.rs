//! Application runtime and the single platform-event entry point.
mod context;
mod deferred_edit;
mod native_focus;
mod pointer_barrier;
mod policy;
mod suspension;

use web_time::{Duration, Instant};

use super::super::component::{Component, EventPropagation, clear_component_hover_subtree};
use super::super::focus::{ComponentId, FocusManager};
use super::super::interaction::{
    BlurEvent, FocusEvent, ImeSession, KeyCode, KeyboardEventType, PointerPhase, UiEvent,
    WindowEvent,
};
use super::super::renderer::UIRenderContext;
use super::context::{
    ApplicationAction, CaptureRequest, ClipboardCommand, CursorIcon, EventCtx, ImeCandidateArea,
    RuntimeOutcome,
};
use super::dispatch::{
    advance_component_animations, cancel_component_interactions, contains, dispatch_to_component,
    reconcile_component,
};
use super::overlay::{OverlayId, OverlaySpec};

/// 一次同步或派发产生的全部宿主输出，按协调、事件、焦点回调的实际顺序收集。
#[derive(Default)]
struct Effects {
    closed: Vec<OverlayId>,
    actions: Vec<ApplicationAction>,
    clipboard: Vec<ClipboardCommand>,
}

/// Owns the component tree and all application-global UI state.
pub struct UiRuntime {
    root: Box<dyn Component>,
    focus: FocusManager,
    /// 复用单次遍历的注册空间，每次同步仍从实际可见树收集。
    registrations: Vec<(ComponentId, Option<usize>)>,
    pointer_capture: Option<ComponentId>,
    /// 覆盖层关闭时消费整个按压手势，防止释放/点击重新落入正文。
    pointer_barrier: pointer_barrier::PointerBarrier,
    overlays: Vec<OverlaySpec>,
    ime: ImeSession,
    cursor: CursorIcon,
    ime_candidate_area: Option<ImeCandidateArea>,
    scale_factor: f64,
    started_at: Instant,
    last_tick: Instant,
    elapsed: Duration,
    delta: Duration,
    redraw_requested: bool,
}

impl UiRuntime {
    pub fn new(root: impl Component + 'static) -> Self {
        Self::from_boxed(Box::new(root))
    }

    pub fn from_boxed(root: Box<dyn Component>) -> Self {
        let now = Instant::now();
        Self {
            root,
            focus: FocusManager::new(),
            registrations: Vec::new(),
            pointer_capture: None,
            pointer_barrier: pointer_barrier::PointerBarrier::default(),
            overlays: Vec::new(),
            ime: ImeSession::new(),
            cursor: CursorIcon::Default,
            ime_candidate_area: None,
            scale_factor: 1.0,
            started_at: now,
            last_tick: now,
            elapsed: Duration::ZERO,
            delta: Duration::ZERO,
            redraw_requested: true,
        }
    }

    pub fn root(&self) -> &dyn Component {
        self.root.as_ref()
    }

    pub fn root_mut(&mut self) -> &mut dyn Component {
        self.root.as_mut()
    }

    pub fn focused(&self) -> Option<ComponentId> {
        self.focus.get_focused()
    }

    pub fn pointer_capture(&self) -> Option<ComponentId> {
        self.pointer_capture
    }

    pub fn overlays(&self) -> &[OverlaySpec] {
        &self.overlays
    }

    pub fn scale_factor(&self) -> f64 {
        self.scale_factor
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn delta(&self) -> Duration {
        self.delta
    }

    /// 推进原时钟及组件树动画；宿主须消费 redraw_requested 安排重绘。
    /// 本方法不启动平台计时器，也不会因稳定组件而持续请求帧。
    pub fn tick(&mut self, now: Instant) -> RuntimeOutcome {
        self.delta = now.saturating_duration_since(self.last_tick);
        self.elapsed = now.saturating_duration_since(self.started_at);
        self.last_tick = now;
        self.redraw_requested |= advance_component_animations(self.root.as_mut(), now);
        self.outcome(false, Effects::default())
    }

    /// 在没有平台输入事件时同步组件声明的延迟交互状态。
    ///
    /// 宿主完成模型事务后可立即调用本方法，使焦点、覆盖层和 IME 状态在用户
    /// 下一次输入前生效。该入口不伪造键盘或指针事件，也不会重复执行业务命令。
    pub fn synchronize(&mut self) -> RuntimeOutcome {
        let old_focus = self.focus.get_focused();
        let mut effects = Effects::default();
        self.reconcile_component_state(Vec::new(), &mut effects);
        self.finish_focus_change(old_focus, &mut effects, false);
        self.outcome(false, effects)
    }

    pub fn render(&mut self, ctx: &mut UIRenderContext) {
        self.root.render(ctx);
        self.redraw_requested = false;
    }

    pub fn request_redraw(&mut self) {
        self.redraw_requested = true;
    }

    fn reconcile_component_state(
        &mut self,
        closed_overlays: Vec<OverlayId>,
        effects: &mut Effects,
    ) {
        let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
        let mut ctx = EventCtx::new(
            self.focus.get_focused(),
            self.pointer_capture,
            active_overlays,
            closed_overlays,
        );
        self.registrations.clear();
        let mut pending_capture = self.pointer_capture;
        reconcile_component(
            self.root.as_mut(),
            &mut ctx,
            &mut self.registrations,
            &mut pending_capture,
        );
        self.focus.synchronize_focus_order(&self.registrations);
        if pending_capture.is_some() {
            self.pointer_capture = None;
        }

        self.apply_context(&mut ctx, effects);
    }

    fn exit_overlay_focus_trap(&mut self, overlay: &OverlaySpec) {
        if overlay.modal {
            self.focus.exit_focus_trap(overlay.id);
        }
    }

    fn finish_focus_change(
        &mut self,
        old_focus: Option<ComponentId>,
        effects: &mut Effects,
        pointer_origin: bool,
    ) {
        let new_focus = self.focused();
        if old_focus == new_focus {
            return;
        }
        self.ime.clear();
        if new_focus.is_none() {
            // 控件可能已从可见树移除，不能依赖它仍能收到 Blur。
            self.ime_candidate_area = None;
        }
        if let Some(id) = old_focus {
            let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
            let mut ctx =
                EventCtx::new(new_focus, self.pointer_capture, active_overlays, Vec::new());
            let event = UiEvent::Blur(BlurEvent {
                target_id: id.to_string(),
            });
            ctx.authorize_runtime_focus_lifecycle(&event, pointer_origin);
            self.root.handle_event(&mut ctx, &event);
            self.apply_context(&mut ctx, effects);
        }
        if let Some(id) = new_focus {
            let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
            let mut ctx =
                EventCtx::new(new_focus, self.pointer_capture, active_overlays, Vec::new());
            let event = UiEvent::Focus(FocusEvent {
                target_id: id.to_string(),
            });
            ctx.authorize_runtime_focus_lifecycle(&event, pointer_origin);
            self.root.handle_event(&mut ctx, &event);
            self.apply_context(&mut ctx, effects);
        }
        self.redraw_requested = true;
    }

    fn outcome(&self, consumed: bool, effects: Effects) -> RuntimeOutcome {
        RuntimeOutcome {
            consumed,
            redraw_requested: self.redraw_requested,
            cursor: self.cursor,
            ime_candidate_area: self.ime_candidate_area,
            focused: self.focus.get_focused(),
            pointer_capture: self.pointer_capture,
            closed_overlays: effects.closed,
            application_actions: effects.actions,
            clipboard_commands: effects.clipboard,
        }
    }
}

#[cfg(test)]
#[path = "engine/focus_chord_tests.rs"]
mod focus_chord_tests;
#[cfg(test)]
#[path = "engine/tests.rs"]
mod tests;

#[path = "engine/dispatch.rs"]
mod dispatch;

#[cfg(test)]
#[path = "engine/overlay_down_tests.rs"]
mod overlay_down_tests;
