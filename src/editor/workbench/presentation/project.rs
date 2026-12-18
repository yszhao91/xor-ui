//! 项目搜索输入的持久组件分发。

use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn project_content_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "project").then(|| Self::dock_content_rect(panel_rect))
            })
    }

    pub(in crate::editor::workbench) fn dispatch_project_search_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self.project_content_rect() else {
            return EventPropagation::Continue;
        };
        if self.read_state(|s| s.project_browser.enabled && !s.project_browser.catalog) {
            return EventPropagation::Continue;
        }
        let parent_world = self.transform.world_transform;
        self.with_state(|state| {
            panels::configure_project_search(&mut state.project_search, rect);
            panels::configure_project_directory(&mut state.project_directory, rect);
            state.project_search.update_transform(&parent_world);
            state.project_directory.update_transform(&parent_world);
            let folder_propagation =
                Component::handle_event(&mut state.project_directory, ctx, event);
            if state.refresh_asset_directory() {
                ctx.request_redraw();
            }
            if folder_propagation == EventPropagation::Stop {
                return folder_propagation;
            }
            let before = state.project_search.value().to_string();
            let propagation = Component::handle_event(&mut state.project_search, ctx, event);
            if state.project_search.value() != before {
                state.refresh_asset_search_query();
                ctx.request_redraw();
            }
            propagation
        })
    }
}
