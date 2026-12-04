//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Breadcrumb {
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
        Rect::new(0.0, 0.0, self.natural_width(), self.natural_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();

        if self.config.show_background {
            ctx.fill_rounded_rect(
                bounds,
                bounds.width,
                bounds.height,
                8.0,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        if self.items.is_empty() {
            ctx.fill_rounded_rect(
                Rect::new(PADDING_X, PADDING_Y, 120.0, ITEM_HEIGHT),
                120.0,
                ITEM_HEIGHT,
                6.0,
                theme.colors.bg_layout,
            );
            ctx.draw_text(
                "No breadcrumbs",
                Point::new(PADDING_X + 12.0, PADDING_Y + ITEM_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        for layout in self.layouts() {
            let Some(item) = self.items.get(layout.index) else {
                continue;
            };
            let disabled = self.config.disabled || item.disabled;
            let hovered = self.hovered_index == Some(layout.index) && !disabled;
            let pressed = self.pressed_index == Some(layout.index) && !disabled;
            let selected = self.selected_index == Some(layout.index);
            let current = self.is_current(layout.index);

            if pressed {
                ctx.fill_rounded_rect(
                    layout.item_rect,
                    layout.item_rect.width,
                    layout.item_rect.height,
                    6.0,
                    theme.colors.component_active,
                );
            } else if hovered {
                ctx.fill_rounded_rect(
                    layout.item_rect,
                    layout.item_rect.width,
                    layout.item_rect.height,
                    6.0,
                    theme.colors.component_hover,
                );
            } else if current || selected {
                ctx.fill_rounded_rect(
                    layout.item_rect,
                    layout.item_rect.width,
                    layout.item_rect.height,
                    6.0,
                    theme.colors.bg_layout,
                );
            }

            let color = if disabled {
                theme.colors.text_disabled
            } else if current {
                theme.colors.text_primary
            } else if item.href.is_some() || self.can_activate(layout.index) {
                theme.colors.primary
            } else {
                theme.colors.text_secondary
            };

            if let (Some(icon), Some(icon_rect)) = (item.icon, layout.icon_rect) {
                let _ = ctx.draw_semantic_icon(
                    icon,
                    Point::new(icon_rect.x, icon_rect.y),
                    ICON_SIZE,
                    color,
                );
            }

            ctx.draw_text(
                &item.title,
                Point::new(layout.text_rect.x, layout.text_rect.y + ITEM_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                color,
                13.0,
            );

            if let Some(separator_rect) = layout.separator_rect {
                self.render_separator(ctx, separator_rect);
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
                    .item_at(point)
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
                    .item_at(point)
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

                if let Some(index) = self.item_at(point) {
                    self.activate_item(index);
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
                self.move_focus(-1)
            }
            _ if event.is_key_down(KeyCode::Right) || event.is_key_down(KeyCode::Down) => {
                self.move_focus(1)
            }
            _ if event.is_key_down(KeyCode::Home) => self.set_focus_to_edge(true),
            _ if event.is_key_down(KeyCode::End) => self.set_focus_to_edge(false),
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                if let Some(index) = self.hovered_index.or(self.selected_index)
                    && self.activate_item(index)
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
