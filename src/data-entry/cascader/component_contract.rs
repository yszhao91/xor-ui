//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Cascader {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.overlay_bounds();
        let disabled = self.config.disabled;
        if self
            .overlay
            .reconcile(ctx, &mut self.is_open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.clear_popup_transients();
            self.state = CascaderState::Normal;
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        if self.is_open {
            let dropdown = self.dropdown_bounds();
            Rect::new(0.0, 0.0, self.size.0.max(dropdown.width), dropdown.bottom())
        } else {
            self.control_bounds()
        }
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if self.config.disabled {
            self.state = CascaderState::Disabled;
            self.is_open = false;
        }
        self.render_control(ctx);
        ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
            self.render_dropdown(ctx);
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        if self.config.disabled {
            self.state = CascaderState::Disabled;
            self.is_open = false;
            self.hovered_target = None;
            self.pressed_target = None;
            return EventPropagation::Continue;
        }

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.hovered_target = self.target_at(point);
                self.state = if self.control_bounds().contains(point) {
                    CascaderState::Hover
                } else if self.is_open {
                    CascaderState::Focus
                } else {
                    CascaderState::Normal
                };
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_target = self.target_at(point);
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_target = None;
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let inside_before_close = self.local_bounds().contains(point);
                if !inside_before_close {
                    return EventPropagation::Continue;
                }

                if let Some(target) = self.target_at(point) {
                    self.activate_target(ctx, target);
                    self.hovered_target = Some(target);
                    self.pressed_target = None;
                    return EventPropagation::Stop;
                }
                EventPropagation::Stop
            }
            Some(PointerPhase::Leave) => {
                self.hovered_target = None;
                self.pressed_target = None;
                self.state = if self.is_open {
                    CascaderState::Focus
                } else {
                    CascaderState::Normal
                };
                EventPropagation::Continue
            }
            _ => match event {
                _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                    if !self.is_open && self.open_popup(ctx) {
                        return EventPropagation::Stop;
                    }
                    if let Some(CascaderTarget::Option { level, index }) = self.hovered_target
                        && self.activate_option(ctx, level, index)
                    {
                        return EventPropagation::Stop;
                    }
                    EventPropagation::Continue
                }
                _ if event.is_key_down(KeyCode::Escape) => {
                    if runtime_closed {
                        EventPropagation::Stop
                    } else {
                        EventPropagation::Continue
                    }
                }
                _ if event.is_key_down(KeyCode::Tab) => EventPropagation::Continue,
                _ if event.is_key_down(KeyCode::Up) => self.move_hover(-1),
                _ if event.is_key_down(KeyCode::Down) => self.move_hover(1),
                _ if event.is_key_down(KeyCode::Left) => self.move_column(-1),
                _ if event.is_key_down(KeyCode::Right) => self.move_column(1),
                _ if event.is_key_down(KeyCode::Home) => self.set_hover_edge(false),
                _ if event.is_key_down(KeyCode::End) => self.set_hover_edge(true),
                _ => EventPropagation::Continue,
            },
        }
    }
}
