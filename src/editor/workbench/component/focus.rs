//! 目录保留原焦点身份；正文由各自原组件注册，不再复用工作台 UUID。
use super::super::*;
mod input_lifecycle;
impl EditorWorkbench {
    pub(super) fn browser_focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        let browser = self.read_state(|s| {
            s.project_browser
                .enabled
                .then(|| s.project_browser.focus.clone())
                .flatten()
        });
        if self.keeps_original_file_menu_focus_target() {
            return Some(crate::core::FocusRegistration::new(self.component_id));
        }
        browser
            .filter(|key| {
                self.dock_layout
                    .get_active_panel_rects()
                    .iter()
                    .any(|(id, _)| id == key)
            })
            .map(|_| crate::core::FocusRegistration::new(self.component_id))
    }
    /// 先按事件原ID送达生命周期，模态与当前Chat作用域不能截断旧输入的失焦。
    pub(super) fn dispatch_body_lifecycle(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let target = match event {
            UiEvent::Focus(value) => &value.target_id,
            UiEvent::Blur(value) => &value.target_id,
            _ => return false,
        };
        let Ok(target) = crate::ComponentId::parse_str(target) else {
            return false;
        };
        self.with_state(|s| {
            if s.command_shelf.dispatch_lifecycle(target, ctx, event) {
                return true;
            }
            if target == s.output_log.edit_target_id() {
                Component::handle_event(&mut s.output_log, ctx, event);
                return true;
            }
            if ai_lifecycle(&mut s.ai_input, &mut s.ai_transcript, ctx, event, target) {
                return true;
            }
            for view in s.chat_editors.values_mut() {
                if ai_lifecycle(&mut view.input, &mut view.transcript, ctx, event, target) {
                    return true;
                }
            }
            false
        })
    }
}
fn ai_lifecycle(
    input: &mut crate::Input,
    transcript: &mut state::ai::AiTranscriptViewState,
    ctx: &mut crate::EventCtx,
    event: &UiEvent,
    target: crate::ComponentId,
) -> bool {
    if target == input.id() {
        Component::handle_event(input, ctx, event);
        return true;
    }
    if target == transcript.edit_target_id() {
        Component::handle_event(transcript, ctx, event);
        return true;
    }
    if transcript
        .workbench
        .actions
        .dispatch_lifecycle(target, ctx, event)
    {
        return true;
    }
    for select in [
        &mut transcript.workbench.session_select,
        &mut transcript.workbench.agent_select,
    ] {
        if target == select.id() {
            Component::handle_event(select, ctx, event);
            return true;
        }
    }
    false
}
