//! 选择弹窗组件契约及事件。
use super::*;
impl Component for WorkbenchPicker {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        self.open.then_some(self.window.capture_id())
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.window.cancel_drag(ctx);
        self.scrollbar.cancel(ctx);
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.transform.local_rect_to_world(self.dialog_rect());
        let disabled = self.items.is_empty();
        if self
            .overlay
            .reconcile(ctx, &mut self.open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.window.cancel_drag(ctx);
            self.scrollbar.cancel(ctx);
            self.search.focused = false;
        }
        if self.open && ctx.captured_pointer().is_none() {
            ctx.capture_pointer(self.window.capture_id());
        }
    }

    fn update_transform(&mut self, parent_world: &xor_ui::Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        if changed {
            self.configure_search();
        }
        changed
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.search);
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }
        ctx.with_render_layer(RenderLayer::MODAL, |ctx| {
            self.clamp_scroll();
            rendering::render_picker(self, ctx);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.window.cancel_drag(ctx);
            self.scrollbar.cancel(ctx);
            self.search.focused = false;
        }
        if !self.open {
            return EventPropagation::Continue;
        }
        if self.scroll_event(ctx, event) {
            if event.is_primary_pointer_event(crate::PointerPhase::Down) {
                ctx.request_focus(self.search.id());
            }
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Escape) {
            return self.close(ctx);
        }
        if event.is_key_down(KeyCode::Enter) {
            return self.confirm(ctx);
        }
        if event.is_key_down(KeyCode::Up) {
            self.selected = self.selected.saturating_sub(1);
            self.keep_selected_visible();
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Down) {
            self.selected = (self.selected + 1).min(self.visible.len().saturating_sub(1));
            self.keep_selected_visible();
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        let point = self.transform.event_point_to_local(event);
        let title_bar = self.title_bar_rect();
        let initial_dialog = self.initial_dialog_rect();
        let window_event =
            self.window
                .handle_event(ctx, event, point, title_bar, initial_dialog, self.size);
        if window_event.geometry_changed {
            self.configure_search();
            self.reconcile_runtime_state(ctx);
        }
        if window_event.consumed {
            return EventPropagation::Stop;
        }

        let previous = self.search.value().to_string();
        let search_result = Component::handle_event(&mut self.search, ctx, event);
        if self.search.value() != previous {
            self.rebuild_visible();
            ctx.request_redraw();
        }
        if search_result == EventPropagation::Stop {
            return EventPropagation::Stop;
        }

        if event.is_primary_pointer_event(xor_ui::PointerPhase::Click)
            && let Some(point) = self.transform.event_point_to_local(event)
        {
            let (cancel, confirm) = self.action_rects();
            if cancel.contains(point) {
                return self.close(ctx);
            }
            if confirm.contains(point) {
                return self.confirm(ctx);
            }
            if let Some((visible_index, _)) = self
                .row_rects()
                .iter()
                .enumerate()
                .find(|(_, (_, rect))| rect.contains(point))
            {
                self.selected = self.scroll_row + visible_index;
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Stop
    }
}
