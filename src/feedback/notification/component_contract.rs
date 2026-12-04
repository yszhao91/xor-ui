//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Notification {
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
        if self.closed {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        } else {
            Rect::new(0.0, 0.0, self.width, self.height())
        }
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if self.closed {
            self.close_rect = None;
            return;
        }

        let theme = current_theme();
        let bounds = self.local_bounds();
        let bg = if self.hovered {
            theme.colors.bg_elevated
        } else {
            theme.colors.bg_container
        };

        ctx.fill_rounded_rect(bounds, bounds.width, bounds.height, 8.0, bg);
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        let icon_x = PADDING_X;
        let icon_y = PADDING_Y + 1.0;
        let _ = ctx.draw_semantic_icon(
            self.status_icon(),
            Point::new(icon_x, icon_y),
            ICON_SIZE,
            self.status_color(),
        );

        let text_x = icon_x + ICON_SIZE + 12.0;
        let text_width = if self.config.closable {
            self.width - text_x - CLOSE_HIT_SIZE - PADDING_X
        } else {
            self.width - text_x - PADDING_X
        }
        .max(0.0);

        ctx.draw_text(
            if self.config.message.is_empty() {
                "Notification"
            } else {
                &self.config.message
            },
            Point::new(text_x, PADDING_Y + 4.0),
            TextAlign::Left,
            TextBaseline::Top,
            theme.colors.text_primary,
            15.0,
        );

        if let Some(description) = &self.config.description {
            ctx.fill_rounded_rect(
                Rect::new(text_x, PADDING_Y + 31.0, text_width, 1.0),
                text_width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );
            ctx.draw_text(
                description,
                Point::new(text_x, PADDING_Y + 42.0),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                13.0,
            );
        }

        if self.config.closable {
            let close_rect = self.close_rect();
            self.close_rect = Some(close_rect);
            if self.close_interaction.hovered || self.close_interaction.pressed {
                let close_bg = if self.close_interaction.pressed {
                    theme.colors.component_active
                } else {
                    theme.colors.component_hover
                };
                ctx.fill_rounded_rect(
                    close_rect,
                    close_rect.width,
                    close_rect.height,
                    6.0,
                    close_bg,
                );
            }
            let icon_color = if self.close_interaction.hovered {
                theme.colors.text_primary
            } else {
                theme.colors.text_secondary
            };
            let icon_pos = Point::new(
                close_rect.x + (close_rect.width - CLOSE_SIZE) / 2.0,
                close_rect.y + (close_rect.height - CLOSE_SIZE) / 2.0,
            );
            let _ = ctx.draw_semantic_icon(SemanticIcon::Close, icon_pos, CLOSE_SIZE, icon_color);
        } else {
            self.close_rect = None;
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.closed {
            return EventPropagation::Continue;
        }

        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };
        let bounds = self.local_bounds();
        let inside = bounds.contains(point);
        let close_inside = self
            .close_rect
            .or_else(|| self.config.closable.then(|| self.close_rect()))
            .is_some_and(|rect| rect.contains(point));

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered = inside;
                self.close_interaction.pointer_move(close_inside);
                if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                self.close_interaction.reset_transient();
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                if matches!(
                    self.close_interaction.pointer_down(close_inside),
                    ControlEventOutcome::Pressed
                ) || inside
                {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                if matches!(
                    self.close_interaction.pointer_up(close_inside),
                    ControlEventOutcome::Clicked
                ) && self.config.closable
                {
                    self.close();
                    return EventPropagation::Stop;
                }
                if inside {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if close_inside && self.config.closable {
                    self.close();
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
