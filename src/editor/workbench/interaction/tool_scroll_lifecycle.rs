//! 原工具滑块由原session持有手势资格，Runtime原捕获和原树实例共同核验。
use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn panel_tab_instance(
        &self,
        key: &str,
    ) -> Option<ComponentId> {
        let panel = self.dock_layout.panel_for_tab(key)?;
        self.dock_layout
            .panel(&panel)?
            .tabs
            .iter()
            .find(|tab| tab.key == key)
            .map(DockPanelTab::instance_id)
    }
    pub(in crate::editor::workbench) fn cancel_owned_tool_scroll(
        &self,
        ctx: &mut crate::EventCtx,
    ) -> bool {
        let changed = self.with_state(|state| {
            let mut changed = false;
            for session in state.tool_panel_sessions.values_mut() {
                if session
                    .scroll_drag
                    .is_some_and(|drag| drag.source.owner == self.component_id)
                {
                    session.scroll_drag = None;
                    changed = true;
                }
            }
            changed
        });
        if changed {
            if ctx.captured_pointer() == Some(self.component_id) {
                ctx.release_pointer(self.component_id);
            }
            ctx.request_redraw();
        }
        changed
    }
    pub(in crate::editor::workbench) fn reconcile_tool_scroll(&self, ctx: &mut crate::EventCtx) {
        let visible = self.dock_layout.get_active_panel_rects();
        let changed = self.with_state(|state| {
            let mut changed = false;
            for (id, session) in &mut state.tool_panel_sessions {
                let Some(drag) = session.scroll_drag else {
                    continue;
                };
                if drag.source.owner != self.component_id {
                    continue;
                }
                let valid = ctx.captured_pointer() == Some(self.component_id)
                    && visible.iter().any(|(key, _)| key == id)
                    && self.panel_tab_instance(id) == Some(drag.source.tab);
                if !valid {
                    session.scroll_drag = None;
                    changed = true;
                }
            }
            changed
        });
        if changed {
            if ctx.captured_pointer() == Some(self.component_id) {
                ctx.release_pointer(self.component_id);
            }
            ctx.request_redraw();
        }
    }
}
