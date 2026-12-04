//! 层级搜索输入与焦点分发；过滤属于视图，不产生场景编辑历史。
use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_hierarchy_search_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let rect = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(id, rect)| (id == "hierarchy").then(|| Self::dock_content_rect(rect)));
        let Some(rect) = rect else {
            return EventPropagation::Continue;
        };
        let world = self.transform.world_transform;
        self.with_state(|state| {
            panels::configure_hierarchy_search(&mut state.hierarchy_search, rect);
            state.hierarchy_search.update_transform(&world);
            let before = state.hierarchy_search.value().to_string();
            let clear = matches!(event, UiEvent::Keyboard(key)
                if key.event_type == KeyboardEventType::Down && key.key == KeyCode::Escape)
                && state.hierarchy_search.focused
                && !before.is_empty();
            let propagation = if clear {
                state.hierarchy_search.set_value("");
                EventPropagation::Stop
            } else {
                Component::handle_event(&mut state.hierarchy_search, ctx, event)
            };
            if state.hierarchy_search.value() != before {
                state.hierarchy_scroll_row = 0;
                ctx.request_redraw();
            }
            propagation
        })
    }
}
