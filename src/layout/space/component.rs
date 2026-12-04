use super::*;
impl Component for Space {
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

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn layout(&mut self) {
        self.layout_children();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        // Space 本身不渲染任何内容，只负责布局和渲染子组件

        // 更新子组件的世界变换
        let world_transform = self.scroll.world(self.transform.world_transform);
        for child in &mut self.children {
            child
                .transform_mut()
                .update_world_transform(&world_transform);
        }

        let clip = self.overflow != Overflow::Visible;
        if clip {
            ctx.push_clip(self.scroll.content_viewport());
        }
        ctx.push_transform(0.0, -self.scroll.offset);
        // 渲染所有子组件
        for child in &mut self.children {
            child.render(ctx);
        }
        ctx.pop_transform();
        if clip {
            ctx.pop_clip();
        }
        self.scroll.render(ctx);
    }

    fn handle_event(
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
        // 将事件传递给子组件（从后往前，顶层优先）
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
