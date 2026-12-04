//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for ButtonGroup {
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

    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        self.transform.update_world_transform(parent_world)
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        for (index, rect) in self.local_button_rects() {
            let mut button =
                Button::new(self.visual_config_for_index(index)).size(rect.width, rect.height);
            button.transform_mut().set_position(rect.x, rect.y);
            if self.hovered_index == Some(index) {
                button.hovered = true;
            }
            Component::render(&mut button, ctx);
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered_index = self.button_index_at_event_point(event);
                if self.hovered_index.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                self.pressed_index = self.button_index_at_event_point(event);
                if self.pressed_index.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                let released_index = self.button_index_at_event_point(event);
                if self.pressed_index.is_some() && self.pressed_index == released_index {
                    let index = released_index.expect("released index checked above");
                    self.clicked_index = Some(index);
                    if matches!(self.config.mode, ButtonGroupMode::Radio) {
                        self.selected_index = Some(index);
                    }
                    if let Some(callback) = &self.config.buttons[index].on_click {
                        callback();
                    }
                    self.pressed_index = None;
                    EventPropagation::Stop
                } else {
                    self.pressed_index = None;
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(index) = self.button_index_at_event_point(event) {
                    self.clicked_index = Some(index);
                    if matches!(self.config.mode, ButtonGroupMode::Radio) {
                        self.selected_index = Some(index);
                    }
                    if let Some(callback) = &self.config.buttons[index].on_click {
                        callback();
                    }
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered_index = None;
                self.pressed_index = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
