//! 原SCM表控件按本Runtime真实Tab配置；不执行Git、不新增作者或动作队列。
use super::*;
use crate::EditorToolPanelPresentation;
use crate::editor::workbench::state::view_interaction::ViewSource;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn configure_scm_actions(
        &self,
        ctx: Option<&mut crate::EventCtx>,
    ) {
        let visible = self.dock_layout.get_active_panel_rects();
        self.with_state(|state| {
            let mut changed = false;
            for (id, session) in &mut state.tool_panel_sessions {
                if session.model.presentation != EditorToolPanelPresentation::SourceControl {
                    continue;
                }
                let geometry = visible
                    .iter()
                    .find(|(key, _)| key == id)
                    .and_then(|(_, rect)| {
                        Some((Self::dock_content_rect(*rect), self.panel_tab_instance(id)?))
                    });
                if let Some((bounds, tab)) = geometry {
                    if session.scm_actions.bind_source(ViewSource {
                        owner: self.component_id,
                        tab,
                    }) {
                        session.hover_point = None;
                        changed = true;
                    }
                    session.scm_actions.configure_projection(
                        &session.model,
                        bounds,
                        session.scroll_y,
                        self.transform.world_transform,
                        None,
                    );
                } else if session.scm_actions.deactivate(self.component_id) {
                    session.hover_point = None;
                    changed = true;
                }
            }
            if changed && let Some(ctx) = ctx {
                ctx.request_redraw();
            }
        });
    }

    pub(in crate::editor::workbench) fn dispatch_scm_actions(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        self.with_state(|state| {
            let mut handled = false;
            let mut actions = Vec::new();
            for session in state.tool_panel_sessions.values_mut() {
                if session.model.presentation != EditorToolPanelPresentation::SourceControl
                    || !session.scm_actions.owned_by(self.component_id)
                {
                    continue;
                }
                let (consumed, requests) = session.scm_actions.dispatch(&session.model, ctx, event);
                handled |= consumed;
                actions.extend(requests.into_iter().map(EditorToolPanelRequest::Action));
            }
            state.tool_panel_requests.extend(actions);
            handled
        })
    }

    pub(in crate::editor::workbench) fn clear_owned_scm_actions(&self, ctx: &mut crate::EventCtx) {
        self.with_state(|state| {
            for session in state.tool_panel_sessions.values_mut() {
                if session.scm_actions.clear_owned(self.component_id, ctx)
                    && session.hover_point.take().is_some()
                {
                    ctx.request_redraw();
                }
            }
        });
    }
}
