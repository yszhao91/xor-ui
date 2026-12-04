//! 真实会话与助手目录配置，不保存第二会话状态。
use super::*;
use crate::{SelectOption, Size};
pub(in crate::editor::workbench) fn visit_controls(
    state: &mut EditorWorkbenchState,
    visitor: &mut dyn FnMut(&mut dyn Component),
) {
    let view = &mut state.ai_transcript.workbench;
    if !view.session_select.config.options.is_empty() {
        visitor(&mut view.session_select);
    }
    if !view.agent_select.config.options.is_empty() {
        visitor(&mut view.agent_select);
    }
    for toolbar in view.actions.all_mut() {
        if !toolbar.items.is_empty() {
            visitor(toolbar);
        }
    }
}
pub(in crate::editor::workbench) fn configure(
    state: &mut EditorWorkbenchState,
    panel: Rect,
    parent: Transform2D,
) {
    if state.ai_transcript.workbench.source_conversation_id != state.ai_model.conversation_id {
        state
            .ai_transcript
            .workbench
            .actions
            .cancel_pending_activation();
        state.ai_transcript.renew_edit_target();
    }
    let model = &state.ai_model;
    let view = &mut state.ai_transcript.workbench;
    if view.source_conversation_id != model.conversation_id {
        state.ai_input.set_value(&model.draft);
        view.source_conversation_id = model.conversation_id.clone();
        view.restore_top = None;
        view.expanded_tools.clear();
        view.collapsed_reasoning.clear();
        view.append_messages.clear();
        state.ai_transcript.offset_from_bottom = 0.0;
        state.ai_transcript.max_offset = 0.0;
        state.ai_transcript.cache.clear();
        state.ai_transcript.selection = None;
        state.ai_transcript.suppress_selection_click = false;
    }
    view.session_select.config.options = model
        .conversations
        .iter()
        .map(|session| {
            SelectOption::new(&session.id, &session.title)
                .description(status::message_count(session.message_count))
        })
        .collect();
    view.session_select.config.placeholder = if model.conversation_title.is_empty() {
        t("editor.ai_new_chat")
    } else {
        model.conversation_title.clone()
    };
    view.agent_select.config.options = model
        .composer_catalog
        .iter()
        .filter(|item| item.kind == crate::EditorAiSuggestionKind::Agent)
        .map(|item| SelectOption::new(&item.id, &item.label))
        .collect();
    view.agent_select.config.placeholder = if model.active_agent_title.is_empty() {
        t("editor.ai_agent")
    } else {
        model.active_agent_title.clone()
    };
    for (select, value, rect) in [
        (
            &mut view.session_select,
            model.conversation_id.as_str(),
            geometry::session_rect(panel),
        ),
        (
            &mut view.agent_select,
            model.active_agent_id.as_str(),
            geometry::agent_rect(panel),
        ),
    ] {
        select.config.disabled =
            model.busy || model.history_busy || select.config.options.is_empty();
        select.set_borderless(true);
        select.config.size = Size::Small;
        select.config.show_search = select.config.options.len() > 6;
        select.size = (rect.width, rect.height);
        select.transform_mut().set_position(rect.x, rect.y);
        select.update_transform(&parent);
        select.set_value(value);
    }
    super::actions::configure(state, panel, parent);
}
