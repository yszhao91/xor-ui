//! 唯一Component实现：布局接入、焦点/指针生命周期、事件路由及原渲染入口。
use super::*;

impl Component for PropertyGrid {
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

    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.id))
    }

    fn text_edit_state(&self) -> Option<crate::TextEditState> {
        // 初始焦点仍在Grid时，菜单读取同一原Input能力；没有内联编辑时保持原领域资格。
        self.edit
            .as_ref()
            .and_then(|edit| edit.input.text_edit_state())
    }

    fn reconcile_runtime_state(&mut self, _ctx: &mut crate::core::EventCtx) {
        self.consume_color_result(_ctx);
        // 运行时可先消费Escape/Tab/外侧按下；子Select协调结束后清理字段mask。
        if self
            .select_edit
            .as_ref()
            .is_some_and(|edit| !edit.select.is_open)
        {
            self.select_edit = None;
        }
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        if self.scrollbar_drag.take().is_some() {
            ctx.release_pointer(self.id);
        }
        if self.drag.is_some() {
            let point = self
                .drag
                .as_ref()
                .map(|drag| drag.start_point)
                .unwrap_or_default();
            let _ = self.finish_numeric_drag(point, true, ctx);
        }
        self.hovered_target = None;
        self.pressed_target = None;
        ctx.request_redraw();
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if let Some(edit) = &mut self.edit {
            visitor(&mut edit.input);
        }
        if let Some(edit) = &mut self.select_edit {
            visitor(&mut edit.select);
        }
        if let Some(edit) = &mut self.color_edit {
            visitor(&mut edit.picker);
        }
    }

    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut crate::EventCtx,
        _target: ComponentId,
        _event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        self.consume_color_result(ctx);
        propagation
    }

    fn update_transform(&mut self, parent_world: &crate::core::Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        self.sync_editor_rect();
        self.sync_select_rect();
        self.sync_color_rect();
        changed
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_grid(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.handle_grid_event(ctx, event)
    }
}
