//! 原运行时上下文提交；覆盖层与最终显式焦点请求按生命周期协调。
use super::*;
impl UiRuntime {
    pub(super) fn apply_context(&mut self, ctx: &mut EventCtx, effects: &mut Effects) {
        effects.actions.append(&mut ctx.actions);
        effects.clipboard.append(&mut ctx.clipboard);
        let closed = &mut effects.closed;
        if let Some(request) = ctx.capture_request {
            match request {
                CaptureRequest::Capture(id) => self.pointer_capture = Some(id),
                CaptureRequest::Release(id) if self.pointer_capture == Some(id) => {
                    self.pointer_capture = None;
                }
                CaptureRequest::Release(_) => {}
            }
        }

        for (id, bounds) in ctx.overlay_bounds_to_update.drain(..) {
            if let Some(overlay) = self.overlays.iter_mut().find(|overlay| overlay.id == id) {
                overlay.bounds = bounds;
            }
        }

        for mut overlay in ctx.overlays_to_open.drain(..) {
            // 非模态弹层在存在模态弹层时，继承当前模态的层级基线；
            // Select/Menu/Tooltip 等弹层也会在同一输入通道中一致处理。
            if !overlay.modal
                && let Some(modal_z) = self
                    .overlays
                    .iter()
                    .filter(|active| active.modal)
                    .map(|active| active.z_index)
                    .max()
            {
                overlay.z_index = modal_z.saturating_add(overlay.z_index);
            }
            // 空焦点域也须隔离背景。原位替换为非模态时释放旧约束。
            if overlay.modal {
                self.focus
                    .enter_focus_trap(overlay.id, overlay.focus_trap.clone());
            } else if self
                .overlays
                .iter()
                .any(|old| old.id == overlay.id && old.modal)
            {
                self.focus.exit_focus_trap(overlay.id);
            }
            self.overlays.retain(|item| item.id != overlay.id);
            if overlay.blocks_input_below {
                self.cursor = CursorIcon::Default;
            }
            self.overlays.push(overlay);
            self.redraw_requested = true;
        }

        // Close after open so a component that opens and immediately rejects
        // an overlay in the same dispatch ends in the closed state.
        for id in ctx.overlays_to_close.drain(..) {
            if let Some(index) = self.overlays.iter().position(|overlay| overlay.id == id) {
                let overlay = self.overlays.remove(index);
                if overlay.blocks_input_below {
                    self.cursor = CursorIcon::Default;
                }
                self.exit_overlay_focus_trap(&overlay);
                if !closed.contains(&id) {
                    closed.push(id);
                }
                self.redraw_requested = true;
            }
        }

        // 覆盖层先退出旧焦点范围，宿主对重建控件的显式请求才能成为最终焦点。
        if let Some(request) = ctx.focus_request {
            match request {
                Some(id) => {
                    if !self.focus.is_focusable(id) {
                        self.focus.add_to_focus_order(id, None);
                    }
                    self.focus.focus(id);
                }
                None => self.focus.blur_all(),
            }
        }

        if let Some(cursor) = ctx.cursor {
            self.cursor = cursor;
        }
        if let Some(area) = ctx.ime_candidate_area {
            self.ime_candidate_area = area;
        }
        self.redraw_requested |= ctx.redraw_requested;
    }
}
