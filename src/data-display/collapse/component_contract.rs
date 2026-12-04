//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Collapse {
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
        Rect::new(0.0, 0.0, self.width, self.total_height().max(HEADER_HEIGHT))
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();

        if self.config.bordered {
            ctx.fill_rounded_rect(
                bounds,
                bounds.width,
                bounds.height,
                8.0,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        if self.panels.is_empty() {
            ctx.draw_text(
                "No panels",
                Point::new(bounds.width / 2.0, bounds.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        let mut y = 0.0;
        for (index, panel) in self.panels.iter().enumerate() {
            let active = self.active_keys.contains(&panel.key);
            let hovered = self.hovered_key.as_deref() == Some(panel.key.as_str());
            let header = Rect::new(0.0, y, self.width, HEADER_HEIGHT);
            let header_bg = if panel.disabled {
                theme.colors.bg_elevated
            } else if hovered {
                theme.colors.component_hover
            } else {
                theme.colors.bg_container
            };

            ctx.fill_rounded_rect(header, header.width, header.height, 0.0, header_bg);

            let icon = if active {
                SemanticIcon::Expand
            } else {
                SemanticIcon::Collapse
            };
            let icon_color = if panel.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_secondary
            };
            let _ = ctx.draw_semantic_icon(
                icon,
                Point::new(16.0, y + (HEADER_HEIGHT - ICON_SIZE) / 2.0),
                ICON_SIZE,
                icon_color,
            );

            let text_color = if panel.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            ctx.draw_text(
                &panel.header,
                Point::new(42.0, y + HEADER_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                14.0,
            );

            y += HEADER_HEIGHT;

            if active {
                let content = Rect::new(0.0, y, self.width, CONTENT_HEIGHT);
                ctx.fill_rounded_rect(
                    content,
                    content.width,
                    content.height,
                    0.0,
                    theme.colors.bg_container,
                );
                let content_text = panel.content.as_deref().unwrap_or("Panel content");
                ctx.draw_text(
                    content_text,
                    Point::new(42.0, y + 20.0),
                    TextAlign::Left,
                    TextBaseline::Top,
                    theme.colors.text_secondary,
                    13.0,
                );
                y += CONTENT_HEIGHT;
            }

            if index + 1 < self.panels.len() || self.config.bordered {
                ctx.fill_rounded_rect(
                    Rect::new(0.0, y - 1.0, self.width, 1.0),
                    self.width,
                    1.0,
                    0.0,
                    theme.colors.border_secondary,
                );
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered_key = self.header_at(point).and_then(|index| {
                    (!self.panels[index].disabled).then(|| self.panels[index].key.clone())
                });
                if self.hovered_key.is_some() || self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_key = None;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(index) = self.header_at(point) {
                    let key = self.panels[index].key.clone();
                    self.toggle(&key);
                    EventPropagation::Stop
                } else if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ => EventPropagation::Continue,
        }
    }
}
