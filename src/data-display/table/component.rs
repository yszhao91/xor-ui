//! Table 组件契约与输入。
use super::super::collection_navigation as navigation;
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

    fn focus_registration(&self) -> Option<crate::FocusRegistration> {
        (!self.visible_range().is_empty()).then(|| crate::FocusRegistration::new(self.scrollbar.id))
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
        self.focus.paint(ctx, self.local_bounds());
    }
    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.focus.update(ctx, self.scrollbar.id, event);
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
                let hovered = self
                    .row_at(point)
                    .and_then(|index| self.rows.get(index))
                    .map(|row| row.key.clone());
                if hovered != self.hovered_row_key {
                    self.hovered_row_key = hovered;
                    ctx.request_redraw();
                }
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
                if self.local_bounds().contains(point) && self.focus_registration().is_some() {
                    ctx.request_focus(self.scrollbar.id);
                    ctx.request_redraw();
                }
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

                ctx.request_redraw();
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
                if self.hovered_row_key.take().is_some() || self.pressed_row_key.is_some() {
                    ctx.request_redraw();
                }
                self.pressed_row_key = None;
                EventPropagation::Continue
            }
            _ => match navigation::key(ctx, self.scrollbar.id, event) {
                Some(key @ (KeyCode::Down | KeyCode::Up | KeyCode::Home | KeyCode::End)) => {
                    let result = self.move_hover(key);
                    if result == EventPropagation::Stop {
                        ctx.request_redraw();
                    }
                    result
                }
                Some(KeyCode::Enter | KeyCode::Space) => {
                    let Some(key) = self.hovered_row_key.clone() else {
                        return EventPropagation::Continue;
                    };
                    if let Some(index) = self
                        .visible_range()
                        .find(|i| self.rows[*i].key == key && !self.rows[*i].disabled)
                    {
                        ctx.request_redraw();
                        self.toggle_selection(index);
                        EventPropagation::Stop
                    } else {
                        EventPropagation::Continue
                    }
                }
                Some(KeyCode::Escape) => {
                    ctx.request_redraw();
                    self.hovered_row_key = None;
                    self.pressed_row_key = None;
                    EventPropagation::Continue
                }
                _ => EventPropagation::Continue,
            },
        }
    }
}
