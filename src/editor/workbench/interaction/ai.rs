//! AI 输入仅封装宿主命令；滚动、复制和补全各归 UI 叶，不执行领域业务。
use super::super::*;
use serde_json::json;
use xor_ui::core::component::{Component, EventPropagation};
use xor_ui::core::{EventCtx, KeyCode, PointerPhase, Rect, UiEvent};
#[path = "ai/actions.rs"]
mod actions;
#[path = "ai/header.rs"]
mod header;
#[path = "ai/hover.rs"]
mod hover;
#[path = "ai/scroll.rs"]
mod scroll;
#[path = "ai/selection.rs"]
mod selection;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_ai_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self.ai_panel_rect() else {
            return EventPropagation::Continue;
        };
        self.with_state(|state| {
            panels::ai::configure_input(state, rect);
            state
                .ai_input
                .update_transform(&self.transform.world_transform);
        });
        if self.handle_ai_transcript_event(ctx, event, rect) {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if self.handle_ai_selection(ctx, event, rect) {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let submit_key = matches!(event,UiEvent::Keyboard(key) if key.is_down() && key.key==KeyCode::Enter
            && (!key.shift || key.ctrl || key.meta))
            && self.read_state(|state| state.ai_input.focused);
        if submit_key {
            if self.submit_ai_prompt() {
                ctx.request_redraw();
            }
            return EventPropagation::Stop;
        }
        if self.handle_ai_action(ctx, event, rect) {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let result =
            self.with_state(|state| Component::handle_event(&mut state.ai_input, ctx, event));
        self.with_state(panels::ai::composer::refresh);
        result
    }
    pub(in crate::editor::workbench) fn ai_panel_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(id, rect)| {
                (id == self.read_state(|s| {
                    s.routed_chat_editor
                        .clone()
                        .unwrap_or_else(|| "ai_assistant".into())
                }))
                .then(|| Self::dock_content_rect(rect))
            })
    }
    fn submit_ai_prompt(&self) -> bool {
        let payload=self.with_state(|state| {
            if !panels::ai::can_submit(state) {return None;}
            let prompt=state.ai_input.value().trim().to_string();
            if prompt.is_empty() {return None;}
            state.ai_input.set_value("");
            state.ai_completion_press.cancel_owned(self.component_id);
            state.ai_composer=Default::default();
            Some(json!({"prompt":prompt,"scene":state.scene_name,"selected_entity_id":state.selected_entity_id,
                "selected_entity_ids":state.selected_entity_ids,"selected_asset_id":state.selected_asset_id,"surface":"ai_assistant"}).to_string())
        });
        let Some(payload) = payload else {
            return false;
        };
        self.dispatch_action(EditorAction::QueueHostCommand(
            EditorWorkbenchCommand::new("ai/submit").with_payload(payload),
        ));
        true
    }
    pub(in crate::editor::workbench) fn queue_context_ai_request(
        &self,
        key: &str,
        target: &context::WorkbenchContextTarget,
    ) {
        self.dispatch_action(EditorAction::QueueHostCommand(
            EditorWorkbenchCommand::new(key).with_payload(target.payload()),
        ));
    }
}

#[path = "ai/host.rs"]
mod host;
