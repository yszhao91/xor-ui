//! 平台事件预处理。键盘与指针统一按视觉层级、同层后注册优先。
use super::*;

impl UiRuntime {
    /// 纯展示层允许透传，但不可关闭的阻挡层不得让按键关闭下层窗口。
    fn keyboard_overlay(&self, closes: impl Fn(&OverlaySpec) -> bool) -> Option<usize> {
        self.overlays
            .iter()
            .enumerate()
            .filter(|(_, layer)| layer.blocks_input_below || closes(layer))
            .max_by_key(|(index, layer)| (layer.z_index, *index))
            .filter(|(_, layer)| closes(layer))
            .map(|(index, _)| index)
    }

    pub(super) fn preprocess(&mut self, event: &UiEvent) -> (Vec<OverlayId>, bool) {
        if self.pointer_barrier.consume(event) {
            return (Vec::new(), true);
        }
        let mut closed = Vec::new();
        let mut consumed = false;

        match event {
            UiEvent::Window(WindowEvent::Unfocused) => {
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
                // 移除可关闭模态时可能恢复旧焦点，窗口失焦必须最后生效。
                self.focus.blur_all();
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
                    && (keyboard.shift
                        || self.overlays.iter().any(|layer| layer.modal)
                        || !self.root.handles_tab_navigation()) =>
            {
                if let Some(index) = self.keyboard_overlay(|item| item.close_on_tab) {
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
                if let Some(index) = self.keyboard_overlay(|item| item.close_on_escape) {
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
                        // 当前命中由捕获控件处理，不能继续把同一次按下视为下层的外部点击。
                        if self.overlays[index].blocks_input_below {
                            break;
                        }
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
