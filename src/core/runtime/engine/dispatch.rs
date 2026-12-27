//! dispatch：复用原类型和状态，保留原执行顺序。
use super::*;

impl UiRuntime {
    pub fn dispatch_event(&mut self, event: &UiEvent) -> RuntimeOutcome {
        self.dispatch_with_focus_guard(event, None, None)
    }

    fn dispatch_with_focus_guard(
        &mut self,
        event: &UiEvent,
        expected: Option<Option<ComponentId>>,
        origin: Option<OverlayId>,
    ) -> RuntimeOutcome {
        let old_focus = self.focus.get_focused();
        let mut effects = Effects::default();
        let pointer = event.pointer_position().is_some();
        self.reconcile_component_state(Vec::new(), &mut effects);
        // 先处理隐藏、替换和模态变化，已失效的输入法会话不能吞掉新目标的按键。
        self.finish_focus_change(old_focus, &mut effects, pointer);
        let old_focus = self.focused();
        if expected.is_some_and(|target| target != old_focus) {
            return self.outcome(false, effects);
        }

        // The runtime owns the single IME session. While the platform is
        // composing, keyboard events belong to the IME and must not reach
        // component shortcuts, focus traversal, or overlay policies.
        if matches!(event, UiEvent::Keyboard(keyboard) if keyboard.is_down())
            && self.ime.is_composing()
        {
            return self.outcome(true, effects);
        }

        if event.pointer_position().is_some()
            || matches!(event, UiEvent::Window(WindowEvent::Unfocused))
        {
            self.cursor = CursorIcon::Default;
        }
        if event.is_pointer_event(PointerPhase::Leave) {
            let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
            let mut leave_ctx = EventCtx::new(
                self.focus.get_focused(),
                self.pointer_capture,
                active_overlays,
                Vec::new(),
            );
            clear_component_hover_subtree(self.root.as_mut(), &mut leave_ctx);
            self.apply_context(&mut leave_ctx, &mut effects);
            self.finish_focus_change(old_focus, &mut effects, pointer);
            return self.outcome(false, effects);
        }
        if matches!(event, UiEvent::Window(WindowEvent::Unfocused)) {
            let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
            let mut cancel_ctx = EventCtx::new(
                self.focus.get_focused(),
                self.pointer_capture,
                active_overlays,
                Vec::new(),
            );
            cancel_component_interactions(self.root.as_mut(), &mut cancel_ctx);
            self.apply_context(&mut cancel_ctx, &mut effects);
        }

        let (preprocessed_closed, runtime_consumed) = self.preprocess(event);
        for id in &preprocessed_closed {
            if !effects.closed.contains(id) {
                effects.closed.push(*id);
            }
        }
        if !preprocessed_closed.is_empty() {
            self.reconcile_component_state(preprocessed_closed, &mut effects);
        }

        if let UiEvent::Ime(ime) = event {
            self.ime.handle_ime_event(ime);
            self.redraw_requested = true;
        }

        if runtime_consumed {
            self.finish_focus_change(old_focus, &mut effects, pointer);
            return self.outcome(true, effects);
        }

        let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
        let mut ctx = EventCtx::new(
            self.focus.get_focused(),
            self.pointer_capture,
            active_overlays,
            effects.closed.clone(),
        );
        ctx.deferred_edit_origin = origin;
        let propagation = if event.pointer_position().is_some() {
            if let Some(captured) = self.pointer_capture {
                dispatch_to_component(self.root.as_mut(), captured, &mut ctx, event)
                    .unwrap_or(EventPropagation::Continue)
            } else {
                self.root.handle_event(&mut ctx, event)
            }
        } else {
            self.root.handle_event(&mut ctx, event)
        };
        let mut component_consumed = propagation == EventPropagation::Stop;
        // 指针按下时，如果未显式请求聚焦且当前已有焦点，需要清理旧焦点。
        // 避免一次点击同时触发错误的 focus/hover 联动逻辑。
        if event.is_pointer_event(PointerPhase::Down)
            && old_focus.is_some()
            && ctx.focus_request.is_none()
            && !ctx.overlays_to_open.iter().any(|spec| spec.modal)
        {
            ctx.clear_focus();
        }
        let deferred = self.take_overlay_edit(&mut ctx);
        self.pointer_barrier
            .begin_opened_overlay(event, &ctx, &self.overlays);
        self.apply_context(&mut ctx, &mut effects);
        self.finish_focus_change(old_focus, &mut effects, pointer);

        if let Some((id, target, command)) = deferred {
            let result =
                self.dispatch_with_focus_guard(&UiEvent::Edit(command), Some(target), Some(id));
            component_consumed |= result.consumed;
            effects.actions.extend(result.application_actions);
            effects.clipboard.extend(result.clipboard_commands);
            for id in result.closed_overlays {
                if !effects.closed.contains(&id) {
                    effects.closed.push(id);
                }
            }
        }
        self.outcome(component_consumed, effects)
    }
}
