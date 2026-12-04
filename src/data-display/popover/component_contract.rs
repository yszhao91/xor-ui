//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Popover {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.overlay_bounds();
        let disabled = !self.has_popup_content();
        if self
            .overlay
            .reconcile(ctx, &mut self.open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.trigger_pressed = false;
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        self.trigger_rect()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_trigger(ctx);
        ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
            self.render_popup(ctx);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.handle_pointer_move(ctx, point)
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.trigger_hovered = false;
                if self.config.trigger == PopoverTrigger::Hover {
                    self.close_popup(ctx);
                }
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.handle_pointer_click(ctx, point)
            }
            _ if event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right)
                || event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right) =>
            {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                if self.config.trigger == PopoverTrigger::ContextMenu
                    && self.trigger_rect().contains(point)
                {
                    self.trigger_pressed = true;
                    self.open_popup(ctx);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            UiEvent::Focus(focus) if self.config.trigger == PopoverTrigger::Focus => {
                if self.matches_focus_target(focus) {
                    self.open_popup(ctx);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            UiEvent::Blur(blur) if self.config.trigger == PopoverTrigger::Focus => {
                if self.matches_blur_target(blur) {
                    self.close_popup(ctx);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            UiEvent::Keyboard(keyboard) if keyboard.is_down() => {
                self.handle_keyboard_key(ctx, keyboard.key, runtime_closed)
            }
            _ => EventPropagation::Continue,
        }
    }
}

impl Component for Popconfirm {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.overlay_bounds();
        let disabled = !self.has_popup_content();
        if self
            .overlay
            .reconcile(ctx, &mut self.open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.trigger_pressed = false;
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        self.trigger_rect()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_trigger(ctx);
        ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
            self.render_popup(ctx);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.trigger_hovered = self.trigger_rect().contains(point);
                if self.trigger_hovered || self.open {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.trigger_pressed = self.trigger_rect().contains(point);
                if self.trigger_pressed || self.open {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.trigger_pressed = false;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.handle_click(ctx, point)
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.trigger_hovered = false;
                self.trigger_pressed = false;
                EventPropagation::Continue
            }
            UiEvent::Keyboard(keyboard) if keyboard.is_down() => {
                self.handle_keyboard_key(ctx, keyboard.key, runtime_closed)
            }
            _ => EventPropagation::Continue,
        }
    }
}
