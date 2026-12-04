//! 视图按钮只路由真实宿主动作；复制直接使用原运行时剪贴板出口。
use super::*;
use crate::editor::workbench::state::ai::AiPanelAction;
impl EditorWorkbench {
    pub(super) fn handle_ai_action(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        panel: Rect,
    ) -> bool {
        if !event.is_primary_pointer_event(PointerPhase::Click) {
            return false;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return false;
        };
        if !panels::ai::geometry::compact(panel)
            && panels::ai::geometry::model_rect(panel).width > 0.
            && panels::ai::geometry::model_rect(panel).contains(point)
        {
            self.open_ai_settings(ctx);
            return true;
        }
        if !panels::ai::transcript::rect(panel).contains(point) {
            return false;
        }
        let action = self.read_state(|state| {
            state
                .ai_transcript
                .hits
                .iter()
                .find(|hit| hit.rect.contains(point))
                .map(|hit| hit.action.clone())
                .or_else(|| {
                    state.ai_transcript.markdown_hits.iter().find_map(|hit| {
                        if !hit.viewport.contains(point) {
                            return None;
                        }
                        state
                            .ai_transcript
                            .cache
                            .get(&hit.cache_key)?
                            .layout()?
                            .code_copy_target(point, hit.origin)
                            .map(|target| AiPanelAction::CopyCode {
                                message_id: hit.message_id.clone(),
                                source_range: target.source_range,
                            })
                    })
                })
        });
        let Some(action) = action else {
            return false;
        };
        self.apply_ai_panel_action(ctx, action);
        true
    }
    pub(super) fn apply_ai_panel_action(&self, ctx: &mut EventCtx, action: AiPanelAction) {
        let approve = matches!(&action, AiPanelAction::Approve(_));
        match action {
            AiPanelAction::CopyCode {
                message_id,
                source_range,
            } => {
                if let Some(text) = self.read_state(|state| {
                    panels::ai::turns::source(&state.ai_model, &message_id)
                        .and_then(|text| text.get(source_range).map(str::to_string))
                }) {
                    ctx.write_clipboard_text(text);
                }
            }
            AiPanelAction::ToggleReasoning(id) => {
                self.with_state(|state| {
                    state.ai_transcript.workbench.restore_top = Some(
                        state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom,
                    );
                    if !state
                        .ai_transcript
                        .workbench
                        .collapsed_reasoning
                        .remove(&id)
                    {
                        state.ai_transcript.workbench.collapsed_reasoning.insert(id);
                    }
                });
            }
            AiPanelAction::ExpandTool(id) => {
                self.with_state(|state| {
                    state.ai_transcript.workbench.restore_top = Some(
                        state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom,
                    );
                    if !state.ai_transcript.workbench.expanded_tools.remove(&id) {
                        state.ai_transcript.workbench.expanded_tools.insert(id);
                    }
                });
            }
            AiPanelAction::AddContext => {
                self.with_state(|state| {
                    if state.ai_model.history_busy || state.ai_input.has_ime_preedit() {
                        return;
                    }
                    let caret = state.ai_input.caret_grapheme_index();
                    let (start, end) = state.ai_input.selection().unwrap_or((caret, caret));
                    if state
                        .ai_input
                        .replace_grapheme_range(start, end, "@")
                        .is_ok()
                    {
                        panels::ai::composer::refresh(state);
                    }
                });
                ctx.request_focus(self.read_state(|state| state.ai_input.id()));
            }
            AiPanelAction::Prompt(index) => {
                if self.read_state(|state| state.ai_model.history_busy) {
                    return;
                }
                self.with_state(|state| {
                    let prompt = panels::ai::empty::prompt_for_state(index, state);
                    state.ai_input.set_value(prompt);
                });
                ctx.request_focus(self.read_state(|state| state.ai_input.id()));
            }
            AiPanelAction::CopyArguments(id) => {
                if let Some(text) = self.read_state(|state| {
                    state
                        .ai_model
                        .tools
                        .iter()
                        .find(|tool| tool.id == id)
                        .map(|tool| tool.arguments.clone())
                }) {
                    ctx.write_clipboard_text(text);
                }
            }
            AiPanelAction::Copy(id) => {
                if let Some(text) =
                    self.read_state(|state| panels::ai::turns::source(&state.ai_model, &id))
                {
                    ctx.write_clipboard_text(text);
                }
            }
            AiPanelAction::Approve(id) | AiPanelAction::Reject(id) => {
                let command = if approve { "ai/approve" } else { "ai/reject" };
                self.dispatch_action(EditorAction::QueueHostCommand(
                    EditorWorkbenchCommand::new(command)
                        .with_payload(json!({"proposal_id":id}).to_string()),
                ));
            }
        }
    }
    pub(super) fn open_ai_settings(&self, ctx: &mut EventCtx) {
        ctx.submit_action(
            crate::EditorSettingsWindowRequest::new(crate::EditorSettingKind::Editor)
                .into_application_action(),
        );
    }
}
