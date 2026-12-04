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
        let mut closed_overlays = self.reconcile_component_state(Vec::new());
        // 组件可在关闭回调中隐藏/重建原目标，必须在新注册集合协调后核验。
        if expected.is_some_and(|target| target != self.focus.get_focused()) {
            if old_focus != self.focus.get_focused() {
                self.dispatch_focus_change(
                    old_focus,
                    self.focus.get_focused(),
                    &mut closed_overlays,
                    event.pointer_position().is_some(),
                );
            }
            return self.outcome(false, closed_overlays, Vec::new(), Vec::new());
        }

        // The runtime owns the single IME session. While the platform is
        // composing, keyboard events belong to the IME and must not reach
        // component shortcuts, focus traversal, or overlay policies.
        if matches!(event, UiEvent::Keyboard(keyboard) if keyboard.is_down())
            && self.ime.is_composing()
        {
            return self.outcome(true, closed_overlays, Vec::new(), Vec::new());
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
            self.apply_context(&mut leave_ctx, &mut closed_overlays);
            return self.outcome(
                false,
                closed_overlays,
                leave_ctx.actions,
                leave_ctx.clipboard,
            );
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
            self.apply_context(&mut cancel_ctx, &mut closed_overlays);
        }

        let (preprocessed_closed, runtime_consumed) = self.preprocess(event);
        for id in &preprocessed_closed {
            if !closed_overlays.contains(id) {
                closed_overlays.push(*id);
            }
        }
        if !preprocessed_closed.is_empty() {
            let reconciled = self.reconcile_component_state(preprocessed_closed);
            for id in reconciled {
                if !closed_overlays.contains(&id) {
                    closed_overlays.push(id);
                }
            }
        }

        if let UiEvent::Ime(ime) = event {
            self.ime.handle_ime_event(ime);
            self.redraw_requested = true;
        }

        if runtime_consumed {
            let new_focus = self.focus.get_focused();
            if old_focus != new_focus {
                self.ime.clear();
                self.dispatch_focus_change(
                    old_focus,
                    new_focus,
                    &mut closed_overlays,
                    event.pointer_position().is_some(),
                );
            }
            return self.outcome(true, closed_overlays, Vec::new(), Vec::new());
        }

        let active_overlays = self.overlays.iter().map(|overlay| overlay.id).collect();
        let mut ctx = EventCtx::new(
            self.focus.get_focused(),
            self.pointer_capture,
            active_overlays,
            closed_overlays.clone(),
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
        {
            ctx.clear_focus();
        }
        let deferred = self.take_overlay_edit(&mut ctx);
        self.pointer_barrier
            .begin_opened_overlay(event, &ctx, &self.overlays);
        self.apply_context(&mut ctx, &mut closed_overlays);
        let new_focus = self.focus.get_focused();

        if old_focus != new_focus {
            self.ime.clear();
            self.dispatch_focus_change(
                old_focus,
                new_focus,
                &mut closed_overlays,
                event.pointer_position().is_some(),
            );
        }

        if let Some((id, target, command)) = deferred {
            let result =
                self.dispatch_with_focus_guard(&UiEvent::Edit(command), Some(target), Some(id));
            component_consumed |= result.consumed;
            ctx.actions.extend(result.application_actions);
            ctx.clipboard.extend(result.clipboard_commands);
            for id in result.closed_overlays {
                if !closed_overlays.contains(&id) {
                    closed_overlays.push(id);
                }
            }
        }
        self.outcome(
            runtime_consumed || component_consumed,
            closed_overlays,
            ctx.actions,
            ctx.clipboard,
        )
    }

    pub(super) fn preprocess(&mut self, event: &UiEvent) -> (Vec<OverlayId>, bool) {
        if self.pointer_barrier.consume(event) {
            return (Vec::new(), true);
        }
        let mut closed = Vec::new();
        let mut consumed = false;

        match event {
            UiEvent::Window(WindowEvent::Unfocused) => {
                self.focus.blur_all();
                self.pointer_capture = None;
                self.ime.clear();
                self.ime_candidate_area = None;
                let overlays = std::mem::take(&mut self.overlays);
                let mut retained = Vec::with_capacity(overlays.len());
                for overlay in overlays {
                    if overlay.close_on_window_blur {
                        self.exit_overlay_focus_trap(&overlay);
                        closed.push(overlay.id);
                    } else {
                        retained.push(overlay);
                    }
                }
                self.overlays = retained;
                if !closed.is_empty() {
                    self.redraw_requested = true;
                }
            }
            UiEvent::Window(WindowEvent::ScaleFactorChanged { scale_factor }) => {
                self.scale_factor = scale_factor.max(0.1);
                self.redraw_requested = true;
            }
            UiEvent::Keyboard(keyboard)
                if keyboard.event_type == KeyboardEventType::Down
                    && keyboard.key == KeyCode::Tab
                    && !keyboard.ctrl
                    && !keyboard.meta
                    && !keyboard.alt
                    && (keyboard.shift || !self.root.handles_tab_navigation()) =>
            {
                if let Some(index) = self.overlays.iter().rposition(|item| item.close_on_tab) {
                    let overlay = self.overlays.remove(index);
                    self.exit_overlay_focus_trap(&overlay);
                    closed.push(overlay.id);
                }
                if keyboard.shift {
                    self.focus.focus_previous();
                } else {
                    self.focus.focus_next();
                }
                self.redraw_requested = true;
                consumed = true;
            }
            UiEvent::Keyboard(keyboard)
                if keyboard.event_type == KeyboardEventType::Down
                    && keyboard.key == KeyCode::Escape =>
            {
                if let Some(index) = self.overlays.iter().rposition(|item| item.close_on_escape) {
                    let overlay = self.overlays.remove(index);
                    self.exit_overlay_focus_trap(&overlay);
                    closed.push(overlay.id);
                    self.redraw_requested = true;
                    consumed = true;
                }
            }
            _ => {}
        }

        if let Some(point) = event.pointer_position()
            && event.pointer_phase() == Some(PointerPhase::Down)
        {
            let mut overlay_order = self
                .overlays
                .iter()
                .enumerate()
                .map(|(index, overlay)| (overlay.z_index, index, overlay.id))
                .collect::<Vec<_>>();
            overlay_order.sort_by_key(|(z_index, index, _)| (*z_index, *index));

            for (_, _, id) in overlay_order.into_iter().rev() {
                let Some(index) = self.overlays.iter().position(|overlay| overlay.id == id) else {
                    continue;
                };
                let outside = !contains(self.overlays[index].bounds, point);
                if !outside {
                    if self.pointer_capture == Some(self.overlays[index].owner) {
                        continue;
                    }
                    // 命中的阻挡型遮罩应阻断向下层事件传播，避免穿透。
                    if self.overlays[index].blocks_input_below {
                        let owner = self.overlays[index].owner;
                        super::super::dispatch::observe_consumed_overlay_down(
                            self.root.as_mut(),
                            owner,
                            event,
                        );
                        consumed = true;
                        break;
                    }
                    continue;
                }
                if self.overlays[index].close_on_outside_click {
                    let overlay = self.overlays.remove(index);
                    self.exit_overlay_focus_trap(&overlay);
                    closed.push(overlay.id);
                    self.redraw_requested = true;
                    if overlay.blocks_input_below {
                        consumed = true;
                        break;
                    }
                } else if self.overlays[index].blocks_input_below {
                    // 命中阻挡型且不关闭的遮罩时同样应阻断穿透。
                    consumed = true;
                    break;
                }
            }
        }
        if consumed && !closed.is_empty() && event.is_pointer_event(PointerPhase::Down) {
            self.pointer_barrier.begin(event);
        }
        (closed, consumed)
    }
}
