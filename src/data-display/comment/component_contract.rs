//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Comment {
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
        Rect::new(
            0.0,
            0.0,
            self.width,
            self.total_height_for_width(self.width),
        )
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_comment_at(ctx, Point::new(0.0, 0.0), self.width, 0);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let Some(point) = self.event_point(event) else {
                    self.hovered = false;
                    self.hovered_action = None;
                    return EventPropagation::Continue;
                };
                self.hovered = self.local_bounds().contains(point);
                self.hovered_action = self
                    .action_at(point)
                    .filter(|action| !action.disabled)
                    .map(CommentAction::key);
                if self.hovered {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.event_point(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_action = self
                    .action_at(point)
                    .filter(|action| !action.disabled)
                    .map(CommentAction::key);
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_action = None;
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.event_point(event) else {
                    return EventPropagation::Continue;
                };
                if let Some(action) = self.action_at(point).filter(|action| !action.disabled) {
                    let key = action.key();
                    self.clicked_action = Some(key.clone());
                    self.hovered_action = Some(key);
                    self.pressed_action = None;
                    return EventPropagation::Stop;
                }
                self.pressed_action = None;
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    self.hovered = false;
                    self.hovered_action = None;
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                self.hovered_action = None;
                self.pressed_action = None;
                EventPropagation::Continue
            }
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                if let Some(key) = self.hovered_action.clone() {
                    self.clicked_action = Some(key);
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Escape) => {
                self.hovered_action = None;
                self.pressed_action = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
