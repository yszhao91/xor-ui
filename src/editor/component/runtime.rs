//! Inspector原Component生命周期与子控件事务路由。
use super::*;

impl EditorInspector {
    fn dispatch_property_grid_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        // 事件可提交并销毁内联Input，须在处理前核原仍聚焦的作者子树。
        let restore_owned_focus =
            !matches!(event, UiEvent::Blur(_)) && self.grid_owns_runtime_focus(ctx);
        let propagation = Component::handle_event(&mut self.grid, ctx, event);
        if let Some(action) = self.grid.take_action() {
            self.apply_grid_action(ctx, action, restore_owned_focus);
            ctx.request_redraw();
        }
        propagation
    }
}

impl Component for EditorInspector {
    impl_component_layout_props!();

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        if let Some(action) = self.grid.take_action() {
            let restore_owned_focus = self.grid_owns_runtime_focus(ctx);
            self.apply_grid_action(ctx, action, restore_owned_focus);
            ctx.request_redraw();
        }
    }

    fn finish_suspension(&mut self, ctx: &mut EventCtx) {
        // 子Grid的Blur已完成解析，只消费同一原action；停用不能重聚焦或激活新编辑。
        if let Some(action) = self.grid.take_action() {
            self.apply_grid_action(ctx, action, false);
            ctx.request_redraw();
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

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.search);
        visitor(&mut self.grid);
    }

    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut EventCtx,
        target: crate::ComponentId,
        event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        if let Some(action) = self.grid.take_action() {
            // Runtime刚经原子树投递的捕获目标仍聚焦时，可保留同一作者的焦点。
            let restore_owned_focus = !matches!(event, UiEvent::Blur(_))
                && (ctx.has_focus(target) || self.grid_owns_runtime_focus(ctx));
            self.apply_grid_action(ctx, action, restore_owned_focus);
            ctx.request_redraw();
        }
        propagation
    }

    fn update_transform(&mut self, parent_world: &crate::Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        self.search
            .update_transform(&self.transform.world_transform);
        self.grid.update_transform(&self.transform.world_transform);
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        let mut surface = StyledSurface::from_rect(bounds).style(
            StyleProps::new()
                .size(bounds.width, bounds.height)
                .background(theme.colors.bg_container)
                .border_width(0.0),
        );
        Component::render(&mut surface, ctx);

        if self.grid.settings.is_some() {
            Component::render(&mut self.search, ctx);
            Component::render(&mut self.grid, ctx);
            return;
        }
        let toolbar_border = Rect::new(0.0, TOOLBAR_HEIGHT - 1.0, self.size.0, 1.0);
        let mut toolbar_border = StyledSurface::from_rect(toolbar_border).style(
            StyleProps::new()
                .size(toolbar_border.width, toolbar_border.height)
                .background(theme.colors.border_secondary),
        );
        Component::render(&mut toolbar_border, ctx);
        Component::render(&mut self.search, ctx);
        draw_tool_button(
            ctx,
            self.undo_rect(),
            SemanticIcon::Undo,
            self.session.can_undo(),
        );
        draw_tool_button(
            ctx,
            self.redo_rect(),
            SemanticIcon::Redo,
            self.session.can_redo(),
        );
        Component::render(&mut self.grid, ctx);
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        // 弹层可翻到工具栏或搜索框上方；可见选项须先于这些正文控件命中。
        if event
            .pointer_position()
            .is_some_and(|point| self.property_popup_contains_world_point(point))
        {
            return self.dispatch_property_grid_event(ctx, event);
        }
        if self.handle_history_shortcut(ctx, event) {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        if event.is_primary_pointer_event(PointerPhase::Click)
            && let Some(point) = self.transform.event_point_to_local(event)
            && let Some(button) = self.toolbar_button_at(point)
        {
            match button {
                SemanticIcon::Undo => {
                    self.undo();
                }
                SemanticIcon::Redo => {
                    self.redo();
                }
                _ => {}
            }
            if let Some(focus) = self.grid.focus_registration() {
                ctx.request_focus(focus.id);
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        let previous_query = self.search.value().to_string();
        let search_propagation = Component::handle_event(&mut self.search, ctx, event);
        if self.search.value() != previous_query {
            self.grid.set_query(self.search.value());
            ctx.request_redraw();
        }
        if search_propagation == EventPropagation::Stop {
            return EventPropagation::Stop;
        }

        self.dispatch_property_grid_event(ctx, event)
    }
}
