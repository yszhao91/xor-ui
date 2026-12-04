use super::*;
impl Component for Container {
    impl_component_layout_props!();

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
        let (width, height) = self.size;

        // 渲染背景
        if let Some(bg_color) = self.background {
            if let Some(border) = &self.border {
                ctx.fill_rounded_rect(
                    Rect::new(0.0, 0.0, width, height),
                    width,
                    height,
                    border.radius,
                    bg_color,
                );
            } else {
                ctx.fill_rounded_rect(
                    Rect::new(0.0, 0.0, width, height),
                    width,
                    height,
                    0.0,
                    bg_color,
                );
            }
        }

        // 渲染边框
        if let Some(border) = &self.border {
            ctx.stroke_rounded_rect(
                Rect::new(0.0, 0.0, width, height),
                border.radius,
                border.width,
                border.color,
                None,
            );
        }

        let clip = self.overflow != Overflow::Visible;
        if clip {
            ctx.push_clip(self.scroll.content_viewport());
        }
        ctx.push_transform(0.0, -self.scroll.offset);
        // 绘制和事件必须共享同一套稳定 z-index 排序；相同层级保持声明顺序。
        let mut order = (0..self.children.len()).collect::<Vec<_>>();
        order.sort_by_key(|index| (self.children[*index].z_index(), *index));
        for index in order {
            let z_index = self.children[index].z_index();
            ctx.with_relative_render_layer(z_index, |ctx| self.children[index].render(ctx));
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
        self.dispatch_event(ctx, event)
    }
}

impl ComponentContainer for Container {
    fn children(&self) -> &[Box<dyn Component>] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn Component>> {
        &mut self.children
    }
}
