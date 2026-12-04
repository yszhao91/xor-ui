use super::*;
impl Component for FlexBox {
    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.scroll.id)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        self.scroll.cancel(ctx);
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
        if let Some(bg_color) = self.background {
            let radius = self
                .border
                .as_ref()
                .map(|border| border.radius)
                .unwrap_or(0.0);
            ctx.fill_rounded_rect(
                Rect::new(0.0, 0.0, self.size.0, self.size.1),
                self.size.0,
                self.size.1,
                radius,
                bg_color,
            );
        }

        if let Some(border) = &self.border {
            ctx.stroke_rounded_rect(
                Rect::new(0.0, 0.0, self.size.0, self.size.1),
                border.radius,
                border.width,
                border.color,
                None,
            );
        }

        let should_clip = matches!(
            self.overflow,
            Overflow::Hidden | Overflow::Scroll | Overflow::Auto
        );

        if should_clip {
            let clip_rect = self.scroll.content_viewport();
            ctx.push_clip(clip_rect);
        }

        ctx.push_transform(0.0, -self.scroll.offset);
        for child in &mut self.children {
            child.render(ctx);
        }

        ctx.pop_transform();
        if should_clip {
            ctx.pop_clip();
        }

        self.scroll.render(ctx);
        if crate::core::is_debug_mode() {
            let (world_x, world_y) = self.transform.world_transform.translation();
            let debug_info = crate::core::DebugInfo {
                name: format!(
                    "FlexBox({}x{})",
                    if matches!(
                        self.direction,
                        FlexDirection::Row | FlexDirection::RowReverse
                    ) {
                        "H"
                    } else {
                        "V"
                    },
                    self.children.len()
                ),
                local_bounds: Rect::new(0.0, 0.0, self.size.0, self.size.1),
                world_bounds: Rect::new(world_x, world_y, self.size.0, self.size.1),
                expected_size: self.size,
                actual_size: self.size,
                children_count: self.children.len(),
            };
            ctx.debug_draw_bounds(&debug_info);
        }
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.dispatch_event(ctx, event)
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }
}
