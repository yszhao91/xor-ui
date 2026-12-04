//! 行点击和行按钮复用原动作快照，显式单行/分组目标不受其他表格选区干扰。
use super::*;
impl EditorWorkbench {
    pub(super) fn update_tool_panel_hover(&self, ctx: &mut crate::EventCtx, event: &UiEvent) {
        if !event.is_pointer_event(crate::PointerPhase::Move) {
            return;
        }
        let point = self.transform.event_point_to_local(event);
        let visible = self.dock_layout.get_active_panel_rects();
        let changed = self.with_state(|state| {
            let mut changed = false;
            for (id, session) in &mut state.tool_panel_sessions {
                if session.model.presentation == crate::EditorToolPanelPresentation::SourceControl
                    && !session.scm_actions.owned_by(self.component_id)
                {
                    continue;
                }
                let next = point.filter(|point| {
                    visible
                        .iter()
                        .any(|(key, bounds)| key == id && bounds.contains(*point))
                });
                changed |= session.hover_point != next;
                session.hover_point = next;
            }
            changed
        });
        if changed {
            ctx.request_redraw();
        }
    }
}
