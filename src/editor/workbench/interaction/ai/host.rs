//! 原页签归属只读投影；Pending副本没有共享AI控件生命周期资格。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn owns_routed_ai_view(&self) -> bool {
        self.host_published
            && self.read_state(|s| {
                self.dock_layout
                    .contains_tab_key(s.routed_chat_editor.as_deref().unwrap_or("ai_assistant"))
            })
    }
    /// Leave只退役本宿主的行按压，不清正文选区、草稿或IME。
    pub(in crate::editor::workbench) fn cancel_owned_ai_completion_presses(&self) -> bool {
        if !self.host_published {
            return false;
        }
        self.with_state(|state| state.ai_completion_press.cancel_owned(self.component_id))
    }
    pub(in crate::editor::workbench) fn cancel_owned_ai_interactions(
        &self,
        ctx: &mut EventCtx,
    ) -> bool {
        if !self.host_published {
            return false;
        }
        let keys = self
            .dock_layout
            .all_tabs()
            .into_iter()
            .map(|tab| tab.key)
            .collect::<Vec<_>>();
        self.with_state(|s| {
            let mut changed = s.ai_completion_press.cancel_owned(self.component_id);
            for key in keys {
                if key == "ai_assistant" {
                    changed |= cancel(s, ctx, self.component_id);
                } else if s.chat_editors.contains_key(&key) {
                    changed |= s
                        .with_chat_editor(&key, |s| cancel(s, ctx, self.component_id))
                        .unwrap_or(false);
                }
            }
            changed
        })
    }
}
fn cancel(state: &mut state::EditorWorkbenchState, ctx: &mut EventCtx, owner: ComponentId) -> bool {
    let transcript = &mut state.ai_transcript;
    let drag = transcript.drag.take().is_some();
    let selecting = transcript.selection.as_mut().is_some_and(|selection| {
        let dragging = selection.dragging;
        selection.dragging = false;
        dragging
    });
    transcript.suppress_selection_click = false;
    let completion = state.ai_composer.drag.take().is_some();
    state.ai_composer.suppress_click = false;
    state.ai_composer.dismissed = state.ai_composer.trigger.clone();
    transcript
        .workbench
        .session_select
        .cancel_pointer_interaction(ctx);
    transcript
        .workbench
        .agent_select
        .cancel_pointer_interaction(ctx);
    transcript.workbench.actions.cancel_owned(owner, ctx);
    state::view_interaction::clear_from(&mut transcript.workbench.hovered_action, owner);
    drag || selecting || completion
}
