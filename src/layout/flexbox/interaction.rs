use super::*;

impl FlexBox {
    pub(super) fn dispatch_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.layout_children();

        if self.scroll.handle_bar(&self.transform, ctx, event) {
            self.layout_children();
            return EventPropagation::Stop;
        }
        if self.overflow != Overflow::Visible && !self.scroll.contains_event(&self.transform, event)
        {
            for child in &mut self.children {
                crate::core::clear_component_hover_subtree(child.as_mut(), ctx);
            }
            return EventPropagation::Continue;
        }
        for child in self.children.iter_mut().rev() {
            if child.handle_event(ctx, event) == EventPropagation::Stop {
                return EventPropagation::Stop;
            }
        }
        if self.scroll.handle_wheel(&self.transform, ctx, event) {
            self.layout_children();
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
