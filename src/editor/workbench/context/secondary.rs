//! 活动场景工具认领完整右键手势；空闲仍由原菜单/观察导航处理。
use super::*;
use crate::{KeyCode, SceneEditCapability, SceneToolMode};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_tool_secondary(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        canvas_dispatched: bool,
    ) -> bool {
        let down = event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right);
        let owned = self.context_pointer.as_ref().is_some_and(|g| g.tool_owned);
        if !down {
            if !owned
                || !matches!(
                    event.pointer_phase(),
                    Some(PointerPhase::Up | PointerPhase::Click | PointerPhase::DoubleClick)
                )
                || event.pointer_button() != Some(PointerButton::Right)
            {
                return false;
            }
            // 仍交原Canvas释放捕获，但绝不再走上层菜单；跨帧/无合成Click也保留归属。
            if !canvas_dispatched {
                self.with_scene_canvas_mut(|canvas| {
                    Component::handle_event(canvas, ctx, event);
                });
            }
            if event.is_pointer_event(PointerPhase::Click)
                || event.is_pointer_event(PointerPhase::DoubleClick)
            {
                self.context_pointer = None;
            }
            ctx.request_redraw();
            return true;
        }
        let Some(point) = event.pointer_position() else {
            return false;
        };
        if !self
            .scene_canvas_world_rect()
            .is_some_and(|rect| rect.contains(point))
        {
            return false;
        }
        let policy = self.read_state(|state| {
            let mode = state
                .scene_edit_mode_registry
                .get(state.scene_edit_modes.active())?;
            let active = state.scene_tool.is_sketch_tool()
                || state.scene_tool == SceneToolMode::Eraser
                || mode.has_capability("operation.parameters");
            let keep_line = state.scene_tool == SceneToolMode::Line
                && mode.has_capability(SceneEditCapability::PRESERVE_TOOL_CONTEXT);
            active.then_some((
                mode.default_scene_tool(),
                keep_line,
                mode.id().as_str().to_owned(),
            ))
        });
        let Some((default_tool, keep_line, mode)) = policy else {
            return false;
        };
        let Some(binding) = self
            .profile
            .interaction
            .shortcuts
            .iter()
            .find(|b| {
                b.command == "edit/cancel_context"
                    && b.matches(KeyCode::Escape, false, false)
                    && b.allows_mode(&mode)
            })
            .copied()
        else {
            return false;
        };
        // 原真实Down先排队作取消边界；宿主只丢此前输入，后续新Down不能被清掉。
        if !canvas_dispatched
            && self.dispatch_scene_canvas_event(ctx, event) != EventPropagation::Stop
        {
            return false;
        }
        self.context_pointer = Some(ContextPointerGesture {
            start: self.transform.event_point_to_local(event).unwrap_or(point),
            moved: false,
            opened: false,
            tool_owned: true,
        });
        self.context_menu.set_open(false);
        self.with_state(|state| {
            state.context_menu_request = None;
            if !keep_line {
                state.set_scene_tool(default_tool);
            }
        });
        self.dispatch_host_command(
            ctx,
            EditorWorkbenchCommand::new(binding.command)
                .with_payload(serde_json::json!({"interaction_scope":"secondary"}).to_string()),
        );
        ctx.request_redraw();
        true
    }
}

#[cfg(test)]
mod tests;
