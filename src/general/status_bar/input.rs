//! 状态栏既有指针生命周期与组件接口；命中采用实际显示矩形。
use super::StatusBar;
use crate::core::{
    Component, ComponentTransform, EventPropagation, Point, PointerPhase, Rect, UIRenderContext,
    UiEvent,
};
use crate::impl_component_layout_props;

impl StatusBar {
    fn item_key_at_local_point(&self, point: Point) -> Option<String> {
        self.item_rects().into_iter().find_map(|(index, rect)| {
            let item = self.items.get(index)?;
            if item.clickable && rect.contains(point) {
                Some(item.key.clone())
            } else {
                None
            }
        })
    }

    fn item_key_at_event(&self, event: &UiEvent) -> Option<String> {
        self.transform
            .event_point_to_local(event)
            .and_then(|local| self.item_key_at_local_point(local))
    }

    fn activate_key(&mut self, key: String) -> EventPropagation {
        self.clicked_key = Some(key);
        EventPropagation::Stop
    }
}

impl Component for StatusBar {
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
        self.render_status_bar(ctx);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                self.hovered_key = self.item_key_at_event(event);
                if self.hovered_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                self.pressed_key = self.item_key_at_event(event);
                if self.pressed_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                let key = self.item_key_at_event(event);
                let pressed = self.pressed_key.take();
                match key {
                    Some(key) if pressed.as_ref() == Some(&key) => self.activate_key(key),
                    _ => EventPropagation::Continue,
                }
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(key) = self.item_key_at_event(event) {
                    self.activate_key(key)
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Leave) => {
                self.hovered_key = None;
                self.pressed_key = None;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
