//! List 控件输入与组件契约。
use super::super::collection_navigation as navigation;
use super::*;
impl Component for List {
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
        (!self.items.is_empty()).then(|| crate::FocusRegistration::new(self.scrollbar.id))
    }

    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.scrollbar.id)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.scrollbar.cancel(ctx);
        self.hovered_key = None;
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.viewport_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.scroll_offset = self.scroll_offset.clamp(
            0.0,
            (self.natural_height() - self.viewport_height()).max(0.0),
        );
        let metrics = super::super::collection_scroll::CollectionScrollbar::metrics(
            self.local_bounds(),
            self.natural_height(),
            self.scroll_offset,
        );
        let width = (self.width - if metrics.is_some() { 12.0 } else { 0.0 }).max(0.0);
        ctx.push_clip(Rect::new(0.0, 0.0, width, self.viewport_height()));
        self.render_rows(ctx);
        ctx.pop_clip();
        super::super::collection_scroll::CollectionScrollbar::paint(ctx, metrics);
        self.focus.paint(ctx, self.local_bounds());
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.focus.update(ctx, self.scrollbar.id, event);
        if self.scroll_event(ctx, event) {
            return EventPropagation::Stop;
        }
        if let Some(
            key @ (crate::KeyCode::Up
            | crate::KeyCode::Down
            | crate::KeyCode::Home
            | crate::KeyCode::End),
        ) = navigation::key(ctx, self.scrollbar.id, event)
        {
            let current = self
                .selected_key
                .as_ref()
                .and_then(|key| self.items.iter().position(|item| item.key == *key));
            if let Some(index) = navigation::destination(key, 0..self.items.len(), current, |i| {
                !self.items[i].disabled
            }) {
                self.selected_key = Some(self.items[index].key.clone());
                self.scroll_offset = navigation::reveal(
                    self.scroll_offset,
                    index as f32 * self.row_height(),
                    self.row_height(),
                    self.viewport_height(),
                );
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let hovered = self.item_at(point).and_then(|index| {
                    (!self.items[index].disabled).then(|| self.items[index].key.clone())
                });
                if self.hovered_key != hovered {
                    self.hovered_key = hovered;
                    ctx.request_redraw();
                }
                if self.hovered_key.is_some() || self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Leave) => {
                if self.hovered_key.take().is_some() {
                    ctx.request_redraw();
                }
                EventPropagation::Continue
            }
            Some(PointerPhase::Down)
                if event.is_primary_pointer_event(PointerPhase::Down)
                    && self.item_at(point).is_some_and(|i| !self.items[i].disabled) =>
            {
                ctx.request_focus(self.scrollbar.id);
                EventPropagation::Stop
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(index) = self.item_at(point) {
                    if !self.items[index].disabled {
                        ctx.request_focus(self.scrollbar.id);
                        ctx.request_redraw();
                        self.selected_key = Some(self.items[index].key.clone());
                    }
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ => EventPropagation::Continue,
        }
    }
}
