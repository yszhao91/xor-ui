//! 正文控件均已处理后的场景指针路由，顺序与原工作台合同保持一致。
use super::*;
impl EditorWorkbench {
    pub(super) fn route_canvas_tail(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
        local_event: Option<&UiEvent>,
    ) -> EventPropagation {
        let Some(local_event) = local_event else {
            return EventPropagation::Continue;
        };
        if let UiEvent::Wheel(wheel) = local_event
            && self.handle_panel_wheel(wheel.position, wheel.delta_y)
        {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if self.dispatch_hierarchy_drag_event(ctx, local_event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_scene_canvas_event(ctx, event) == EventPropagation::Stop {
            if local_event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
                && self.profile.scene.show_reference_overlay
                && let Some(scene_rect) = self
                    .dock_layout
                    .get_active_panel_rects()
                    .into_iter()
                    .find_map(|(panel_id, panel_rect)| {
                        (panel_id == "scene").then(|| Self::dock_content_rect(panel_rect))
                    })
            {
                self.select_scene_entity_at(local_event, scene_rect);
            }
            return EventPropagation::Stop;
        }
        if local_event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
            && self.handle_local_click(ctx, local_event) == EventPropagation::Stop
        {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        self.dock_layout.handle_event(ctx, event)
    }
}
