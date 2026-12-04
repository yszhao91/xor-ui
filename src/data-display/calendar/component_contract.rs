//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Calendar {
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
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        self.render_header(ctx);
        match self.config.mode {
            CalendarMode::Month => self.render_month_view(ctx),
            CalendarMode::Year => self.render_year_view(ctx),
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
                self.hovered_control = self.control_at(point);
                self.hovered_date = if self.config.mode == CalendarMode::Month {
                    self.date_at(point)
                } else {
                    None
                };
                self.hovered_month = if self.config.mode == CalendarMode::Year {
                    self.month_at(point)
                } else {
                    None
                };
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                if !self.local_bounds().contains(point) {
                    self.hovered_control = None;
                    self.hovered_date = None;
                    self.hovered_month = None;
                    return EventPropagation::Continue;
                }

                if let Some(control) = self.control_at(point) {
                    match control {
                        CalendarControl::Prev => {
                            if self.config.mode == CalendarMode::Month {
                                self.move_view_month(-1);
                            } else {
                                self.view_year -= 1;
                            }
                        }
                        CalendarControl::Next => {
                            if self.config.mode == CalendarMode::Month {
                                self.move_view_month(1);
                            } else {
                                self.view_year += 1;
                            }
                        }
                        CalendarControl::Mode => self.toggle_mode(),
                        CalendarControl::Today => self.switch_to_today(),
                    }
                    self.hovered_control = Some(control);
                    return EventPropagation::Stop;
                }

                match self.config.mode {
                    CalendarMode::Month => {
                        if let Some(date) = self.date_at(point) {
                            self.select_date(date);
                            return EventPropagation::Stop;
                        }
                    }
                    CalendarMode::Year => {
                        if let Some(month) = self.month_at(point) {
                            self.view_month = month;
                            self.config.mode = CalendarMode::Month;
                            self.clicked_month = Some(month);
                            self.hovered_month = Some(month);
                            return EventPropagation::Stop;
                        }
                    }
                }
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_control = None;
                self.hovered_date = None;
                self.hovered_month = None;
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Left) => self.move_active_date(-1),
            _ if event.is_key_down(KeyCode::Right) => self.move_active_date(1),
            _ if event.is_key_down(KeyCode::Up) => self.move_active_date(-7),
            _ if event.is_key_down(KeyCode::Down) => self.move_active_date(7),
            _ if event.is_key_down(KeyCode::PageUp) => {
                self.move_view_month(-1);
                EventPropagation::Stop
            }
            _ if event.is_key_down(KeyCode::PageDown) => {
                self.move_view_month(1);
                EventPropagation::Stop
            }
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                match self.config.mode {
                    CalendarMode::Month => {
                        if let Some(date) = self.hovered_date.or(self.selected_date) {
                            self.select_date(date);
                            EventPropagation::Stop
                        } else {
                            EventPropagation::Continue
                        }
                    }
                    CalendarMode::Year => {
                        if let Some(month) = self.hovered_month {
                            self.view_month = month;
                            self.clicked_month = Some(month);
                            self.config.mode = CalendarMode::Month;
                            EventPropagation::Stop
                        } else {
                            EventPropagation::Continue
                        }
                    }
                }
            }
            _ if event.is_key_down(KeyCode::Escape) => {
                self.hovered_control = None;
                self.hovered_date = None;
                self.hovered_month = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
