//! pointer：复用原类型和状态，保留原执行顺序。
use super::*;

impl Canvas {
    /// Runtime/复合组件的原hover生命周期；不伪造Up、坐标或终止捕获。
    pub(super) fn clear_pointer_hover(&mut self, ctx: &mut EventCtx) {
        if !self.pointer_inside {
            return;
        }
        self.pointer_inside = false;
        self.last_hit_region = None;
        if let Some(mut pointer) = self.last_pointer_event {
            pointer.phase = CanvasPointerPhase::Leave;
            if let Some(event_fn) = &mut self.event_fn {
                event_fn(pointer);
            }
            if let Some(interaction_fn) = &mut self.interaction_fn {
                interaction_fn(CanvasInteractionEvent::Pointer {
                    pointer,
                    button: None,
                    hit_region: None,
                    inside: false,
                });
            }
        }
        ctx.request_redraw();
    }

    pub(super) fn local_point_for_event(
        &self,
        event: &UiEvent,
        allow_outside: bool,
    ) -> Option<(Point, Point)> {
        let world = event.pointer_position()?;
        let local = self
            .last_render_request
            .as_ref()
            .map(|request| request.viewport.world_rect)
            .filter(|rect| rect.width > 0.0 && rect.height > 0.0)
            .map(|viewport| {
                Point::new(
                    (world.x - viewport.x) * self.config.width / viewport.width,
                    (world.y - viewport.y) * self.config.height / viewport.height,
                )
            })
            .or_else(|| self.transform.event_point_to_local(event))?;
        (allow_outside || self.local_bounds().contains(local)).then_some((world, local))
    }

    pub(super) fn normalize_point(&self, local: Point) -> Point {
        Point::new(
            if self.config.width > 0.0 {
                local.x / self.config.width
            } else {
                0.0
            },
            if self.config.height > 0.0 {
                local.y / self.config.height
            } else {
                0.0
            },
        )
    }

    pub(super) fn emit_pointer(
        &mut self,
        phase: CanvasPointerPhase,
        event: &UiEvent,
        delta: Point,
        allow_outside: bool,
    ) -> Option<CanvasPointerEvent> {
        let (world_position, local_position) = self.local_point_for_event(event, allow_outside)?;
        let delta = if phase == CanvasPointerPhase::Move {
            self.last_pointer_event
                .map(|previous| {
                    Point::new(
                        local_position.x - previous.local_position.x,
                        local_position.y - previous.local_position.y,
                    )
                })
                .unwrap_or(delta)
        } else {
            delta
        };
        let pointer = CanvasPointerEvent {
            phase,
            world_position,
            local_position,
            normalized_position: self.normalize_point(local_position),
            delta,
            modifiers: event.pointer_modifiers(),
        };
        let inside = self.local_bounds().contains(local_position);
        let hit_region = self.context_2d.hit_test(local_position).map(str::to_string);
        self.pointer_inside = inside;
        self.last_pointer_event = Some(pointer);
        self.last_hit_region.clone_from(&hit_region);
        if let Some(event_fn) = &mut self.event_fn {
            event_fn(pointer);
        }
        let button = match phase {
            CanvasPointerPhase::Move => self.active_pointer_button,
            CanvasPointerPhase::Up => self
                .active_pointer_button
                .or_else(|| event.pointer_button()),
            CanvasPointerPhase::Click | CanvasPointerPhase::DoubleClick => self
                .active_pointer_button
                .or_else(|| event.pointer_button())
                .or(Some(PointerButton::Left)),
            CanvasPointerPhase::Down => event.pointer_button(),
            CanvasPointerPhase::Wheel | CanvasPointerPhase::Leave => None,
        };
        if let Some(interaction_fn) = &mut self.interaction_fn {
            interaction_fn(CanvasInteractionEvent::Pointer {
                pointer,
                button,
                hit_region,
                inside,
            });
        }
        Some(pointer)
    }
}
