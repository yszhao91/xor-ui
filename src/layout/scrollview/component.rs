use super::*;
impl Component for ScrollView {
    impl_component_layout_props!();

    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.id)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.dragging_scrollbar = None;
        self.scrollbar_hover = None;
        ctx.release_pointer(self.id);
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        for child in &mut self.children {
            visitor(child.as_mut());
        }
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

    fn layout(&mut self) {
        self.layout_children();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.layout_children();

        ctx.push_clip(self.content_viewport());
        ctx.push_transform(-self.scroll_offset.x, -self.scroll_offset.y);

        let scrolled_world = self.scrolled_world_transform();
        for child in &mut self.children {
            Self::set_child_world_transform(child, &scrolled_world);
            child.render(ctx);
        }

        ctx.pop_transform();
        ctx.pop_clip();

        self.render_scrollbars(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.layout_children();
        if self.handle_scrollbar_event(ctx, event) {
            ctx.request_redraw();
            self.update_scrolled_child_transforms();
            return EventPropagation::Stop;
        }
        if self.dispatch_event_to_children(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if let UiEvent::Wheel(wheel) = event
            && self.should_dispatch_to_children(event)
        {
            let unit = match wheel.wheel_type {
                crate::core::WheelType::Pixel => 1.0,
                crate::core::WheelType::Line => self.config.scroll_speed,
                crate::core::WheelType::Page => self.size.1,
            };
            let dx = if matches!(
                self.config.direction,
                ScrollDirection::Horizontal | ScrollDirection::Both
            ) {
                -(if self.config.direction == ScrollDirection::Horizontal && wheel.delta_x == 0.0 {
                    wheel.delta_y
                } else {
                    wheel.delta_x
                }) * unit
            } else {
                0.0
            };
            let dy = if matches!(
                self.config.direction,
                ScrollDirection::Vertical | ScrollDirection::Both
            ) {
                -wheel.delta_y * unit
            } else {
                0.0
            };
            let old = self.target_scroll_offset;
            self.scroll_by(dx, dy);
            if old != self.target_scroll_offset {
                self.update_scrolled_child_transforms();
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Continue
    }
}

impl ComponentContainer for ScrollView {
    fn children(&self) -> &[Box<dyn Component>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Component>> {
        &mut self.children
    }
    fn render_with_children(&mut self, ctx: &mut UIRenderContext) {
        self.render(ctx);
    }
}
