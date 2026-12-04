//! Table 组件契约与输入。
use super::*;
impl Component for Table {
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

    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.scrollbar.id)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.scrollbar.cancel(ctx);
        self.hovered_row_key = None;
        self.pressed_row_key = None;
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.viewport_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.scroll_offset = self
            .scroll_offset
            .clamp(0.0, (self.content_height() - self.body_height()).max(0.0));
        ctx.push_clip(self.local_bounds());
        self.render_table(ctx);
        ctx.pop_clip();
        super::super::collection_scroll::CollectionScrollbar::paint(ctx, self.scrollbar_metrics());
    }
    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.scroll_event(ctx, event) {
            self.pressed_row_key = None;
            return EventPropagation::Stop;
        }
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(point) = self.event_point(event) else {
                    self.hovered_row_key = None;
                    return EventPropagation::Continue;
                };
                self.hovered_row_key = self
                    .row_at(point)
                    .and_then(|index| self.rows.get(index))
                    .map(|row| row.key.clone());
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = self.event_point(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_row_key = self
                    .row_at(point)
                    .and_then(|index| self.rows.get(index))
                    .filter(|row| !row.disabled)
                    .map(|row| row.key.clone());
                if self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_row_key = None;
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(point) = self.event_point(event) else {
                    return EventPropagation::Continue;
                };
                if !self.local_bounds().contains(point) {
                    self.pressed_row_key = None;
                    return EventPropagation::Continue;
                }

                if self.handle_pagination_click(point) {
                    self.pressed_row_key = None;
                    return EventPropagation::Stop;
                }
                if let Some(column_key) = self.column_at(point) {
                    self.cycle_sort(column_key);
                    self.pressed_row_key = None;
                    return EventPropagation::Stop;
                }
                if let Some(row_index) = self.expandable_row_at(point) {
                    self.toggle_expanded(row_index);
                    self.pressed_row_key = None;
                    return EventPropagation::Stop;
                }
                if let Some(row_index) = self.row_at(point) {
                    self.toggle_selection(row_index);
                    self.pressed_row_key = None;
                    return EventPropagation::Stop;
                }

                self.pressed_row_key = None;
                EventPropagation::Stop
            }
            Some(PointerPhase::Leave) => {
                self.hovered_row_key = None;
                self.pressed_row_key = None;
                EventPropagation::Continue
            }
            _ => match event {
                _ if event.is_key_down(KeyCode::Down) => self.move_hover(1),
                _ if event.is_key_down(KeyCode::Up) => self.move_hover(-1),
                _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                    let Some(key) = self.hovered_row_key.clone() else {
                        return EventPropagation::Continue;
                    };
                    if let Some(index) = self.rows.iter().position(|row| row.key == key) {
                        self.toggle_selection(index);
                        EventPropagation::Stop
                    } else {
                        EventPropagation::Continue
                    }
                }
                _ if event.is_key_down(KeyCode::Escape) => {
                    self.hovered_row_key = None;
                    self.pressed_row_key = None;
                    EventPropagation::Continue
                }
                _ => EventPropagation::Continue,
            },
        }
    }
}
