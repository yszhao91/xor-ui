//! 真实Select/Toolbar先消费事件，再把一次动作交给原命令、设置及菜单入口。
use super::*;
use crate::editor::workbench::state::ai::AiPanelAction;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn close_ai_controls(&self, ctx: &mut EventCtx) {
        if !self.owns_routed_ai_view() {
            return;
        }
        self.with_state(|state| {
            let view = &mut state.ai_transcript.workbench;
            view.session_select.cancel_pointer_interaction(ctx);
            view.agent_select.cancel_pointer_interaction(ctx);
            view.actions.cancel_owned(self.component_id, ctx);
            state::view_interaction::clear_from(&mut view.hovered_action, self.component_id);
        });
    }
    pub(in crate::editor::workbench) fn dispatch_ai_header_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(panel) = self.ai_panel_rect() else {
            return EventPropagation::Continue;
        };
        let parent = self.transform.world_transform;
        let (result, action) = self.with_state(|state| {
            panels::ai::configure_input(state, panel);
            panels::ai::header::configure(state, panel, parent);
            let view = &mut state.ai_transcript.workbench;
            view.session_select
                .set_popup_viewport(self.size.0, self.size.1);
            view.agent_select
                .set_popup_viewport(self.size.0, self.size.1);
            let session_before = view.session_select.selected_value().map(str::to_string);
            let agent_before = view.agent_select.selected_value().map(str::to_string);
            let session = Component::handle_event(&mut view.session_select, ctx, event);
            let agent = if session == EventPropagation::Stop {
                EventPropagation::Continue
            } else {
                Component::handle_event(&mut view.agent_select, ctx, event)
            };
            let session_after = view.session_select.selected_value().map(str::to_string);
            let agent_after = view.agent_select.selected_value().map(str::to_string);
            if session_after != session_before
                && let Some(id) = session_after
            {
                state.host_commands.push(
                    EditorWorkbenchCommand::new("ai/switch_session")
                        .with_payload(json!({"id":id,"draft":state.ai_input.value()}).to_string()),
                );
            }
            if agent_after != agent_before
                && let Some(id) = agent_after
            {
                state
                    .host_commands
                    .push(EditorWorkbenchCommand::new("ai/select_agent").with_payload(id));
            }
            if session == EventPropagation::Stop || agent == EventPropagation::Stop {
                return (EventPropagation::Stop, None);
            }
            let mut result = EventPropagation::Continue;
            for toolbar in state.ai_transcript.workbench.actions.all_mut() {
                // Move/Leave已由原root统一更新所有可见Chat；这里仅消费本次激活。
                if event.is_pointer_event(PointerPhase::Move)
                    || event.is_pointer_event(PointerPhase::Leave)
                {
                    continue;
                }
                let propagation = Component::handle_event(toolbar, ctx, event);
                if let Some(action) = toolbar.take_clicked_key() {
                    return (EventPropagation::Stop, Some(action));
                }
                if propagation == EventPropagation::Stop {
                    result = propagation;
                    break;
                }
            }
            (result, None)
        });
        let Some(action) = action else {
            return result;
        };
        match action.as_str() {
            "new" => {
                let command = self.read_state(|state| {
                    EditorWorkbenchCommand::new("ai/new_session")
                        .with_payload(json!({"draft":state.ai_input.value()}).to_string())
                });
                self.dispatch_action(EditorAction::QueueHostCommand(command));
            }
            "retry_history" => {
                self.dispatch_action(EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(
                    "ai/retry_history",
                )));
            }
            "settings" => self.open_ai_settings(ctx),
            "more" => {
                let rect = panels::ai::geometry::more_rect(panel);
                if self.open_chat_actions_at(ctx, Point::new(rect.x, rect.bottom())) {
                    self.context_menu.retain_opening_release(event);
                }
            }
            "send" => {
                self.submit_ai_prompt();
            }
            "stop" | "continue" => {
                let key = if action == "stop" {
                    "ai/cancel"
                } else {
                    "ai/continue_response"
                };
                self.dispatch_action(EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(
                    key,
                )));
            }
            "add_context" => self.apply_ai_panel_action(ctx, AiPanelAction::AddContext),
            _ => {}
        }
        ctx.request_redraw();
        EventPropagation::Stop
    }
}
