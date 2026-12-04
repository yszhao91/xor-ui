//! 原组件接口、事件路由与弹层状态协调。
use super::*;

impl Component for Tooltip {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        self.refresh_multiline();
        let bounds = self.overlay_bounds();
        let disabled = self.config.title.is_empty();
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
        // 显式字体装配优先于默认owner；后续命中/弹层几何继续使用实际绘制字体。
        self.fonts = ctx.text_renderer.font_system.clone();
        self.viewport = Some(Rect::new(0.0, 0.0, ctx.width as f32, ctx.height as f32));
        self.refresh_multiline();
        if self.config.show_trigger {
            self.render_trigger(ctx);
        }
        ctx.with_elevated_render_layer(RenderLayer::TOOLTIP.z_index(), |ctx| {
            ctx.with_popup_clip(|ctx| self.render_popup(ctx));
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.refresh_multiline();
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
                if self.config.trigger == TooltipTrigger::Hover {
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
                if self.config.trigger == TooltipTrigger::ContextMenu
                    && self.trigger_rect().contains(point)
                {
                    self.trigger_pressed = true;
                    self.open_popup(ctx);
                    return EventPropagation::Stop;
                }
                EventPropagation::Continue
            }
            UiEvent::Focus(focus) if self.config.trigger == TooltipTrigger::Focus => {
                if self.matches_focus_target(focus) {
                    self.open_popup(ctx);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            UiEvent::Blur(blur) if self.config.trigger == TooltipTrigger::Focus => {
                if self.config.id.is_empty() || self.config.id == blur.target_id {
                    self.close_popup(ctx);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            UiEvent::Keyboard(keyboard) if keyboard.is_down() => {
                self.handle_keyboard_key(keyboard.key, runtime_closed)
            }
            _ => EventPropagation::Continue,
        }
    }
}
