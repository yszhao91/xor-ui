//! List 控件输入与组件契约。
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
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.scroll_event(ctx, event) {
            return EventPropagation::Stop;
        }
        let Some(point) = self.event_point(event) else {
            return EventPropagation::Continue;
        };

        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                self.hovered_key = self.item_at(point).and_then(|index| {
                    (!self.items[index].disabled).then(|| self.items[index].key.clone())
                });
                if self.hovered_key.is_some() || self.local_bounds().contains(point) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Leave) => {
                self.hovered_key = None;
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(index) = self.item_at(point) {
                    if !self.items[index].disabled {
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
