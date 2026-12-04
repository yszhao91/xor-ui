//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Carousel {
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

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            10.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 10.0, 1.0, theme.colors.border_secondary, None);

        let content = Rect::new(8.0, 8.0, self.size.0 - 16.0, self.size.1 - 16.0);
        if let Some(slide) = self.current_slide() {
            ctx.fill_rounded_rect(
                content,
                content.width,
                content.height,
                8.0,
                self.slide_color(slide),
            );

            if self.config.effect == CarouselEffect::Fade {
                ctx.fill_rounded_rect(
                    content,
                    content.width,
                    content.height,
                    8.0,
                    [1.0, 1.0, 1.0, 0.18],
                );
            }

            ctx.draw_text(
                &slide.title,
                Point::new(self.size.0 / 2.0, self.size.1 * 0.38),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_primary,
                18.0,
            );
            if let Some(description) = &slide.description {
                ctx.draw_text(
                    description,
                    Point::new(self.size.0 / 2.0, self.size.1 * 0.54),
                    TextAlign::Center,
                    TextBaseline::Middle,
                    theme.colors.text_secondary,
                    13.0,
                );
            }
        } else {
            ctx.fill_rounded_rect(
                content,
                content.width,
                content.height,
                8.0,
                theme.colors.bg_layout,
            );
            ctx.draw_text(
                "No slides",
                Point::new(self.size.0 / 2.0, self.size.1 / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        self.render_nav_button(
            ctx,
            self.prev_rect(),
            SemanticIcon::ChevronLeft,
            self.prev_interaction,
        );
        self.render_nav_button(
            ctx,
            self.next_rect(),
            SemanticIcon::ChevronRight,
            self.next_interaction,
        );

        if self.config.dots {
            for index in 0..self.slides.len() {
                let rect = self.dot_rect(index);
                let active = index == self.active_index;
                let hovered = self.hovered_dot == Some(index);
                let color = if active {
                    theme.colors.primary
                } else if hovered {
                    theme.colors.text_secondary
                } else {
                    theme.colors.border
                };
                ctx.fill_rounded_rect(rect, rect.width, rect.height, rect.height / 2.0, color);
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.last_action = CarouselAction::None;
        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };

        let prev_inside = self.prev_rect().contains(point);
        let next_inside = self.next_rect().contains(point);
        let dot = self.dot_at(point);
        let inside = self.local_bounds().contains(point);

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.prev_interaction.pointer_move(prev_inside);
                self.next_interaction.pointer_move(next_inside);
                self.hovered_dot = dot;
                if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.prev_interaction.reset_transient();
                self.next_interaction.reset_transient();
                self.hovered_dot = None;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let prev_pressed = matches!(
                    self.prev_interaction.pointer_down(prev_inside),
                    ControlEventOutcome::Pressed
                );
                let next_pressed = matches!(
                    self.next_interaction.pointer_down(next_inside),
                    ControlEventOutcome::Pressed
                );
                if prev_pressed || next_pressed || dot.is_some() || inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                let prev_clicked = matches!(
                    self.prev_interaction.pointer_up(prev_inside),
                    ControlEventOutcome::Clicked
                );
                let next_clicked = matches!(
                    self.next_interaction.pointer_up(next_inside),
                    ControlEventOutcome::Clicked
                );
                if prev_clicked {
                    self.previous();
                    EventPropagation::Stop
                } else if next_clicked {
                    self.next();
                    EventPropagation::Stop
                } else if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if prev_inside {
                    self.previous();
                    EventPropagation::Stop
                } else if next_inside {
                    self.next();
                    EventPropagation::Stop
                } else if let Some(index) = dot {
                    self.set_active_index(index);
                    self.last_action = CarouselAction::Select(index);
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
