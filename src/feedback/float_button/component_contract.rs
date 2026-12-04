//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for FloatButton {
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
        Rect::new(0.0, 0.0, self.size, self.size)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.sync_disabled();
        let (bg, border, icon_color) = self.colors();
        let radius = match self.config.shape {
            FloatButtonShape::Circle => self.size / 2.0,
            FloatButtonShape::Square => 8.0,
        };
        let bounds = self.local_bounds();

        ctx.fill_rounded_rect(bounds, bounds.width, bounds.height, radius, bg);
        ctx.stroke_rounded_rect(bounds, radius, 1.0, border, None);

        let icon = if self.config.loading {
            SemanticIcon::Loading
        } else {
            self.config.icon
        };
        let icon_pos = Point::new((self.size - ICON_SIZE) / 2.0, (self.size - ICON_SIZE) / 2.0);
        let _ = ctx.draw_semantic_icon(icon, icon_pos, ICON_SIZE, icon_color);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.sync_disabled();
        self.last_action = FloatButtonAction::None;

        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };
        let inside = self.local_bounds().contains(point);

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.interaction.pointer_move(inside);
                if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.interaction.reset_transient();
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                if matches!(
                    self.interaction.pointer_down(inside),
                    ControlEventOutcome::Pressed
                ) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                if matches!(
                    self.interaction.pointer_up(inside),
                    ControlEventOutcome::Clicked
                ) {
                    self.last_action = FloatButtonAction::Click;
                    EventPropagation::Stop
                } else if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if inside && !self.config.disabled && !self.config.loading {
                    self.last_action = FloatButtonAction::Click;
                    EventPropagation::Stop
                } else if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ => EventPropagation::Continue,
        }
    }
}
