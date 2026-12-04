//! 通用工具面板输入与稳定请求分发。

use xor_ui::core::component::Component;

use super::super::panels::tool_panel::ToolPanelHit;
use super::super::*;
use crate::editor::workbench::host::EditorToolPanelRequest;
mod row_actions;
mod scm;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_tool_panel_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.configure_scm_actions(Some(ctx));
        self.update_tool_panel_hover(ctx, event);
        if self.dispatch_scm_actions(ctx, event) {
            return EventPropagation::Stop;
        }
        let input_result = self.with_state(|state| {
            let sessions = &mut state.tool_panel_sessions;
            let requests = &mut state.tool_panel_requests;
            for (panel_id, session) in sessions.iter_mut() {
                // 被裁切的字段不能盖住标题、底部动作或其他面板的命中。
                let Some(bounds) = self
                    .dock_layout
                    .get_active_panel_rects()
                    .into_iter()
                    .find_map(|(id, bounds)| {
                        (id == *panel_id).then(|| Self::dock_content_rect(bounds))
                    })
                else {
                    continue;
                };
                let layout =
                    panels::tool_panel::layout::build(bounds, &session.model, session.scroll_y);
                if let Some(point) = self.transform.event_point_to_local(event)
                    && !layout.content_clip.contains(point)
                    && !(session.model.presentation
                        == crate::EditorToolPanelPresentation::SourceControl
                        && layout
                            .input_rects
                            .iter()
                            .any(|(id, bounds)| id.as_str() == "message" && bounds.contains(point)))
                    && !session
                        .inputs
                        .values()
                        .any(|input| input.text_context_menu_is_open())
                {
                    continue;
                }
                let mut ids = session.inputs.keys().cloned().collect::<Vec<_>>();
                ids.sort_by_key(|id| !session.inputs[id].text_context_menu_is_open());
                for value_id in ids {
                    if session.model.presentation
                        == crate::EditorToolPanelPresentation::SourceControl
                        && !layout.input_rects.iter().any(|(id, _)| *id == value_id)
                    {
                        continue;
                    }
                    let Some(input) = session.inputs.get_mut(&value_id) else {
                        continue;
                    };
                    let before = input.value().to_string();
                    let propagation = Component::handle_event(input, ctx, event);
                    let changed = before != input.value();
                    if changed && let Some(request) = session.commit_input(&value_id) {
                        requests.push(EditorToolPanelRequest::ValueChanged(request));
                    }
                    if propagation == EventPropagation::Stop {
                        return EventPropagation::Stop;
                    }
                }
            }
            EventPropagation::Continue
        });
        if input_result == EventPropagation::Stop {
            ctx.request_redraw();
            return input_result;
        }

        let Some(local_event) = event
            .pointer_position()
            .and_then(|_| self.event_to_local(event))
        else {
            return EventPropagation::Continue;
        };
        let Some(point) = local_event.pointer_position() else {
            return EventPropagation::Continue;
        };
        let Some((panel_id, content_rect)) = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                let content = Self::dock_content_rect(panel_rect);
                (self.is_tool_panel(&panel_id) && content.contains(point))
                    .then_some((panel_id, content))
            })
        else {
            return EventPropagation::Continue;
        };

        if !local_event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click) {
            return EventPropagation::Continue;
        }
        let hit = self.read_state(|state| {
            let compact = state.tool_panel_sessions.get(&panel_id).is_some_and(|session| session.model.presentation == crate::EditorToolPanelPresentation::SourceControl);
            panels::tool_panel::layout_for_state(&panel_id, content_rect, state).and_then(
                |layout| {
                    let clip = layout.content_clip;
                    layout.hits.into_iter().rev().find_map(|(hit, bounds)| {
                        (bounds.contains(point)
                            && (clip.contains(point) || if compact {
                                matches!(&hit, ToolPanelHit::Action(id) if matches!(id.as_str(), "commit" | "init" | "refresh"))
                            } else { matches!(hit, ToolPanelHit::Action(_)) }))
                        .then_some(hit)
                    })
                },
            )
        });
        let Some(hit) = hit else {
            return EventPropagation::Continue;
        };
        let changed = self.with_state(|state| {
            let Some(session) = state.tool_panel_sessions.get_mut(&panel_id) else {
                return false;
            };
            match hit {
                ToolPanelHit::Section(section_id) => {
                    let Some(section) = session
                        .model
                        .sections
                        .iter_mut()
                        .find(|section| section.id == section_id && section.collapsible)
                    else {
                        return false;
                    };
                    section.collapsed = !section.collapsed;
                    session.scm_actions.invalidate_projection();
                    true
                }
                ToolPanelHit::Boolean(value_id) => {
                    let Some(request) = session.toggle_boolean(&value_id) else {
                        return false;
                    };
                    state
                        .tool_panel_requests
                        .push(EditorToolPanelRequest::ValueChanged(request));
                    true
                }
                ToolPanelHit::Enumeration(value_id) => {
                    let Some(request) = session.cycle_enumeration(&value_id) else {
                        return false;
                    };
                    state
                        .tool_panel_requests
                        .push(EditorToolPanelRequest::ValueChanged(request));
                    true
                }
                ToolPanelHit::TableRow(table_id, row_id) => {
                    let Some(request) = session.select_table_row(&table_id, &row_id) else {
                        return false;
                    };
                    state
                        .tool_panel_requests
                        .push(EditorToolPanelRequest::TableSelectionChanged(request));
                    if session.model.presentation
                        == crate::EditorToolPanelPresentation::SourceControl
                        && let Some(request) = panels::tool_panel::source_control::row_action(
                            &session.model,
                            &table_id,
                            Some(&row_id),
                            &"diff".into(),
                        )
                    {
                        state
                            .tool_panel_requests
                            .push(EditorToolPanelRequest::Action(request));
                    }
                    true
                }
                ToolPanelHit::TableAction(table_id, row_id, action_id) => {
                    // SCM已由原Toolbar消费，不能让被取消的尾Click重新命中当前模型。
                    if session.model.presentation
                        == crate::EditorToolPanelPresentation::SourceControl
                    {
                        return false;
                    }
                    let Some(request) = panels::tool_panel::source_control::row_action(
                        &session.model,
                        &table_id,
                        row_id.as_ref(),
                        &action_id,
                    ) else {
                        return false;
                    };
                    state
                        .tool_panel_requests
                        .push(EditorToolPanelRequest::Action(request));
                    true
                }
                ToolPanelHit::Action(action_id) => {
                    let Some(request) = session.model.action_request(&action_id) else {
                        return false;
                    };
                    state
                        .tool_panel_requests
                        .push(EditorToolPanelRequest::Action(request));
                    true
                }
            }
        });
        if changed {
            ctx.request_redraw();
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
