//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Pagination {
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
        Rect::new(0.0, 0.0, self.natural_width().max(1.0), DEFAULT_HEIGHT)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        if self.config.show_total {
            let end = (self.config.current * self.config.page_size).min(self.config.total);
            let start = if self.config.total == 0 {
                0
            } else {
                (self.config.current - 1) * self.config.page_size + 1
            };
            let text = format!("{start}-{end} / {}", self.config.total);
            ctx.draw_text(
                &text,
                Point::new(0.0, DEFAULT_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                12.0,
            );
        }

        for (target, rect) in self.target_rects() {
            match target {
                PaginationTarget::Prev => {
                    self.render_button(ctx, rect, target, None, Some(SemanticIcon::ChevronLeft))
                }
                PaginationTarget::Next => {
                    self.render_button(ctx, rect, target, None, Some(SemanticIcon::ChevronRight))
                }
                PaginationTarget::Page(page) => {
                    self.render_button(ctx, rect, target, Some(page.to_string()), None)
                }
                PaginationTarget::PageSize(size) => {
                    self.render_button(ctx, rect, target, Some(format!("{size}/p")), None)
                }
                PaginationTarget::Ellipsis => {
                    ctx.draw_text(
                        "...",
                        Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                        TextAlign::Center,
                        TextBaseline::Middle,
                        theme.colors.text_tertiary,
                        12.0,
                    );
                }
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
                self.hovered_target = self
                    .target_at(point)
                    .filter(|target| !self.is_target_disabled(*target));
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
                self.pressed_target = self
                    .target_at(point)
                    .filter(|target| !self.is_target_disabled(*target));
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_target = None;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                if !self.local_bounds().contains(point) {
                    self.hovered_target = None;
                    self.pressed_target = None;
                    return EventPropagation::Continue;
                }

                if let Some(target) = self.target_at(point) {
                    self.activate_target(target);
                    self.hovered_target = Some(target).filter(|t| !self.is_target_disabled(*t));
                    self.pressed_target = None;
                    return EventPropagation::Stop;
                }

                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_target = None;
                self.pressed_target = None;
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Left) || event.is_key_down(KeyCode::PageUp) => {
                if self.activate_target(PaginationTarget::Prev) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Right) || event.is_key_down(KeyCode::PageDown) => {
                if self.activate_target(PaginationTarget::Next) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Home) => {
                if self.activate_target(PaginationTarget::Page(1)) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::End) => {
                if self.activate_target(PaginationTarget::Page(self.page_count())) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                if let Some(target) = self.hovered_target
                    && self.activate_target(target)
                {
                    return EventPropagation::Stop;
                }
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Escape) => {
                self.hovered_target = None;
                self.pressed_target = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
