//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for ActionSegmentGroup {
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
        let hovered = self.hovered_key.as_deref();
        let pressed = self.pressed_key.as_deref();

        for (index, rect) in self.local_segment_rects() {
            let Some(segment) = self.segments.get(index) else {
                continue;
            };
            let is_hovered = hovered == Some(segment.key.as_str());
            let is_pressed = pressed == Some(segment.key.as_str());

            let base_style = StyleProps::new()
                .size(rect.width, rect.height)
                .background(theme.colors.bg_container)
                .border_radius(4.0)
                .border_width(1.0)
                .border_color(theme.colors.border)
                .color(theme.colors.text_primary)
                .font_size(13.0);

            let (state_style, group_state_style, segment_state_style) = if segment.disabled {
                (
                    StyleProps::new()
                        .background(theme.colors.bg_elevated)
                        .color(theme.colors.text_disabled),
                    self.disabled_style,
                    segment.disabled_style,
                )
            } else if segment.active {
                (
                    StyleProps::new()
                        .background([
                            theme.colors.primary[0],
                            theme.colors.primary[1],
                            theme.colors.primary[2],
                            0.12,
                        ])
                        .border_color(theme.colors.primary),
                    self.active_style,
                    segment.active_style,
                )
            } else if is_pressed {
                (
                    StyleProps::new().background(theme.colors.component_active),
                    self.pressed_style,
                    segment.pressed_style,
                )
            } else if is_hovered {
                (
                    StyleProps::new().background(theme.colors.component_hover),
                    self.hover_style,
                    segment.hover_style,
                )
            } else {
                (StyleProps::new(), StyleProps::new(), StyleProps::new())
            };

            let segment_style = base_style
                .merge(self.style)
                .merge(segment.style)
                .merge(state_style)
                .merge(group_state_style)
                .merge(segment_state_style)
                .size(rect.width, rect.height);

            let mut surface = StyledSurface::from_rect(rect).style(segment_style);
            Component::render(&mut surface, ctx);

            let mut text_style = StyleProps::new()
                .color(
                    segment_style
                        .text
                        .color
                        .unwrap_or(theme.colors.text_primary),
                )
                .font_size(segment_style.text.font_size.unwrap_or(13.0));
            if let Some(line_height) = segment_style.text.line_height {
                text_style = text_style.line_height(line_height);
            }
            let mut label = StyledText::new(&segment.label)
                .position(rect.x, rect.y + rect.height / 2.0 - 10.0)
                .align(TextAlign::Center)
                .baseline(TextBaseline::Middle)
                .style(text_style.size(rect.width, 20.0));
            Component::render(&mut label, ctx);
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered_key = self.segment_key_at_event_point(event);
                if self.hovered_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                self.pressed_key = self.segment_key_at_event_point(event);
                if self.pressed_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                let key = self.segment_key_at_event_point(event);
                if self.pressed_key.is_some() && self.pressed_key == key {
                    self.clicked_key = key;
                    self.pressed_key = None;
                    EventPropagation::Stop
                } else {
                    self.pressed_key = None;
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(key) = self.segment_key_at_event_point(event) {
                    self.clicked_key = Some(key);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_key = None;
                self.pressed_key = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
