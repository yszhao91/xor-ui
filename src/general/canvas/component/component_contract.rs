//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Canvas {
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
        Rect::new(0.0, 0.0, self.config.width, self.config.height)
    }

    fn focus_registration(&self) -> Option<FocusRegistration> {
        self.config
            .focusable
            .then(|| FocusRegistration::new(self.component_id))
    }

    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        self.clear_pointer_hover(ctx);
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        if self.pointer_down {
            if let Some(mut pointer) = self.last_pointer_event {
                pointer.phase = CanvasPointerPhase::Up;
                if let Some(event_fn) = &mut self.event_fn {
                    event_fn(pointer);
                }
                if let Some(interaction_fn) = &mut self.interaction_fn {
                    interaction_fn(CanvasInteractionEvent::Pointer {
                        pointer,
                        button: self.active_pointer_button,
                        hit_region: self.last_hit_region.clone(),
                        inside: false,
                    });
                }
            }
            ctx.release_pointer(self.component_id);
        }
        self.pointer_down = false;
        self.pointer_inside = false;
        self.active_pointer_button = None;
        self.selection_marquee = None;
        self.last_hit_region = None;
        ctx.request_redraw();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let bounds = self.local_bounds();
        let mut request = self.render_request();
        // 外部视口必须服从本次渲染已经累计的组件栈，不能依赖事件路径才会
        // 刷新的世界变换缓存，否则首帧会错误地从窗口原点开始绘制。
        let (world_x, world_y) = ctx.get_current_transform();
        request.viewport.world_rect = Rect::new(world_x, world_y, bounds.width, bounds.height);
        self.last_render_request = Some(request.clone());
        if let Some(viewport_fn) = &mut self.viewport_fn {
            viewport_fn(request);
        }
        if let Some(draw_fn) = &mut self.draw_fn {
            draw_fn(&mut self.context_2d);
        }

        ctx.push_clip(bounds);
        if self.config.draw_placeholder {
            ctx.fill_rounded_rect(
                bounds,
                bounds.width,
                bounds.height,
                self.config.style.border.radius.unwrap_or(0.0),
                self.placeholder_background(),
            );
            self.draw_grid(ctx, bounds);
        }
        if self.viewport_fn.is_some() {
            ctx.mark_external_layer();
        }
        if self.config.render_2d_commands {
            self.context_2d.render(ctx);
        }
        self.draw_overlay_label(ctx, bounds);
        self.draw_selection_marquee(ctx);
        ctx.pop_clip();
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if let UiEvent::Keyboard(keyboard) = event
            && ctx.has_focus(self.component_id)
        {
            if let Some(interaction_fn) = &mut self.interaction_fn {
                interaction_fn(CanvasInteractionEvent::Keyboard(keyboard.clone()));
            }
            if keyboard.event_type == KeyboardEventType::Down {
                ctx.request_redraw();
            }
            return if self.config.capture_input {
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            };
        }

        let (phase, allow_outside, delta) = match event {
            UiEvent::Pointer(pointer) => {
                let phase = match pointer.event_type {
                    PointerPhase::Move => CanvasPointerPhase::Move,
                    PointerPhase::Down => CanvasPointerPhase::Down,
                    PointerPhase::Up => CanvasPointerPhase::Up,
                    PointerPhase::Click => CanvasPointerPhase::Click,
                    PointerPhase::DoubleClick => CanvasPointerPhase::DoubleClick,
                    PointerPhase::Enter => {
                        self.pointer_inside = true;
                        return EventPropagation::Continue;
                    }
                    PointerPhase::Leave => {
                        self.clear_pointer_hover(ctx);
                        return EventPropagation::Continue;
                    }
                };
                (phase, self.pointer_down, Point::default())
            }
            UiEvent::Wheel(wheel) => (
                CanvasPointerPhase::Wheel,
                false,
                normalized_wheel_delta(wheel.delta_x, wheel.delta_y, wheel.wheel_type),
            ),
            _ => return EventPropagation::Continue,
        };

        let previous_inside = self.pointer_inside;
        let previous_hit_region = self.last_hit_region.clone();
        let emitted = self.emit_pointer(phase, event, delta, allow_outside);
        let handled = emitted.is_some();
        if self.selection_marquee_mode != CanvasSelectionMarqueeMode::Disabled {
            match phase {
                CanvasPointerPhase::Down if event.pointer_button() == Some(PointerButton::Left) => {
                    self.selection_marquee =
                        emitted.map(|pointer| (pointer.local_position, pointer.local_position));
                }
                CanvasPointerPhase::Move
                    if self.pointer_down
                        && self.active_pointer_button == Some(PointerButton::Left) =>
                {
                    if let (Some((start, _)), Some(pointer)) = (self.selection_marquee, emitted) {
                        self.selection_marquee = Some((start, pointer.local_position));
                    }
                }
                CanvasPointerPhase::Up
                | CanvasPointerPhase::Click
                | CanvasPointerPhase::DoubleClick => self.selection_marquee = None,
                _ => {}
            }
        }
        if phase == CanvasPointerPhase::Down && handled {
            self.pointer_down = true;
            self.active_pointer_button = event.pointer_button();
            if self.config.focusable {
                ctx.request_focus(self.component_id);
            }
            if self.config.capture_input {
                ctx.capture_pointer(self.component_id);
            }
        } else if matches!(
            phase,
            CanvasPointerPhase::Up | CanvasPointerPhase::Click | CanvasPointerPhase::DoubleClick
        ) {
            self.pointer_down = false;
            self.active_pointer_button = None;
            ctx.release_pointer(self.component_id);
        }
        let hover_visual_changed =
            previous_inside != self.pointer_inside || previous_hit_region != self.last_hit_region;
        let needs_redraw = phase != CanvasPointerPhase::Move
            || self.pointer_down
            || self.config.redraw_on_hover
            || hover_visual_changed;
        if handled && needs_redraw {
            ctx.request_redraw();
        }
        if handled && self.config.capture_input {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
