//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Steps {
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
        Rect::new(0.0, 0.0, self.size.0, self.natural_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        if self.steps.is_empty() {
            ctx.draw_text(
                "No steps",
                Point::new(bounds.width / 2.0, bounds.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        for layout in self.step_layouts() {
            let Some(step) = self.steps.get(layout.index) else {
                continue;
            };
            let status = self.effective_status(layout.index);
            self.render_connector(ctx, &layout, status);
            self.render_icon(ctx, &layout, status);

            let disabled = step.disabled;
            let title_color = if disabled {
                theme.colors.text_disabled
            } else if status == StepsStatus::Error {
                theme.colors.error
            } else if status == StepsStatus::Process {
                theme.colors.text_primary
            } else {
                theme.colors.text_secondary
            };
            ctx.draw_text(
                &step.title,
                Point::new(layout.text.x, layout.text.y + 2.0),
                TextAlign::Left,
                TextBaseline::Top,
                title_color,
                13.0,
            );

            if let Some(description) = &step.description {
                ctx.draw_text(
                    description,
                    Point::new(layout.text.x, layout.text.y + 22.0),
                    TextAlign::Left,
                    TextBaseline::Top,
                    if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_tertiary
                    },
                    12.0,
                );
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.hovered_index = self
                    .step_at(point)
                    .filter(|index| self.can_activate(*index));
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_index = self
                    .step_at(point)
                    .filter(|index| self.can_activate(*index));
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_index = None;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                if !self.local_bounds().contains(point) {
                    self.hovered_index = None;
                    self.pressed_index = None;
                    return EventPropagation::Continue;
                }

                if let Some(index) = self.step_at(point) {
                    self.activate_step(index);
                    self.hovered_index = Some(index).filter(|i| self.can_activate(*i));
                    self.pressed_index = None;
                    return EventPropagation::Stop;
                }
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_index = None;
                self.pressed_index = None;
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Left) || event.is_key_down(KeyCode::Up) => {
                self.move_current(-1)
            }
            _ if event.is_key_down(KeyCode::Right) || event.is_key_down(KeyCode::Down) => {
                self.move_current(1)
            }
            _ if event.is_key_down(KeyCode::Home) => {
                if self.activate_step(0) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::End) => {
                if self.steps.is_empty() {
                    EventPropagation::Continue
                } else if self.activate_step(self.steps.len() - 1) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                if let Some(index) = self.hovered_index
                    && self.activate_step(index)
                {
                    return EventPropagation::Stop;
                }
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Escape) => {
                self.hovered_index = None;
                self.pressed_index = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
