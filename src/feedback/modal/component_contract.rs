//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Modal {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let dialog = self.dialog_rect();
        let bounds = self.transform.local_rect_to_world(dialog);
        if self.open && self.config.draggable {
            self.overlay.set_owner(self.window.capture_id());
            ctx.capture_pointer(self.window.capture_id());
        }
        if self.overlay.reconcile(ctx, &mut self.open, bounds, false) == OverlayTransition::Closed {
            self.window.cancel_drag(ctx);
            // Escape已关闭本Modal；覆盖本次协调开头按旧open排入的捕获请求。
            ctx.release_pointer(self.window.capture_id());
            self.last_action = ModalAction::Close;
            self.clear_interaction_state();
        }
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
        (self.open && self.config.draggable).then_some(self.window.capture_id())
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.window.cancel_drag(ctx);
        self.clear_interaction_state();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let layer = RenderLayer::new(self.config.z_index);
        ctx.with_render_layer(layer, |ctx| {
            self.render_modal(ctx, self.size.0, self.size.1);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.window.cancel_drag(ctx);
            self.last_action = ModalAction::Close;
            self.clear_interaction_state();
            return EventPropagation::Stop;
        }
        if !self.open {
            return EventPropagation::Continue;
        }

        if self.config.draggable {
            let point = self.transform.event_point_to_local(event);
            let title_bar = self.title_bar_rect();
            let initial_dialog = self.initial_dialog_rect();
            let window_event =
                self.window
                    .handle_event(ctx, event, point, title_bar, initial_dialog, self.size);
            if window_event.geometry_changed {
                self.reconcile_runtime_state(ctx);
            }
            if window_event.consumed {
                return EventPropagation::Stop;
            }
        }

        let action = match event {
            UiEvent::Keyboard(keyboard) if keyboard.is_down() => self.handle_keyboard(keyboard.key),
            _ if event.is_pointer_event(PointerPhase::Move) => {
                if let Some(point) = self.transform.event_point_to_local(event) {
                    self.handle_mouse_move(point.x, point.y);
                }
                return EventPropagation::Stop;
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => self
                .transform
                .event_point_to_local(event)
                .map_or(ModalAction::None, |point| {
                    self.handle_mouse_click(point.x, point.y)
                }),
            _ => return EventPropagation::Stop,
        };

        self.last_action = action;
        if action == ModalAction::Close {
            self.window.cancel_drag(ctx);
            self.open = true;
            self.overlay.close(ctx, &mut self.open);
            self.clear_interaction_state();
        }
        EventPropagation::Stop
    }
}
