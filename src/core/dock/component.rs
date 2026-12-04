//! Dock单一Component的坐标、捕获、方向指针与布局装配。
use super::*;
impl Component for DockLayout {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        self.bounds
    }

    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        Some(self.interaction_id)
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut crate::core::EventCtx) {
        if self.header_pressed.is_some() && ctx.captured_pointer() != Some(self.interaction_id) {
            self.cancel_header_press(ctx);
        }
        // 显隐/布局API可在无EventCtx时取消；同步时也须释放失去本地交互的原捕获。
        if ctx.captured_pointer() == Some(self.interaction_id)
            && self.header_pressed.is_none()
            && self.pending_tab_drag.is_none()
            && self.dragging_panel.is_none()
            && self.resizing_split.is_none()
        {
            ctx.release_pointer(self.interaction_id);
        }
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        let hovered = self.header_hovered.take().is_some();
        if self.cancel_active_drag() || hovered {
            ctx.request_redraw();
        }
        ctx.release_pointer(self.interaction_id);
        ctx.set_cursor(crate::core::CursorIcon::Default);
    }

    fn layout(&mut self) {
        self.compute_layout();
    }

    /// 公共内容入口仍计算布局；仅省默认render在它之前的紧邻重复布局。
    fn render(&mut self, ctx: &mut UIRenderContext) {
        let local = self.transform().local_transform;
        ctx.push_transform(local.m13, local.m23);
        self.render_content(ctx);
        ctx.pop_transform();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_dock(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if event.is_key_down(crate::core::KeyCode::Escape)
            && (self.resizing_split.is_some() || self.header_pressed.is_some())
        {
            self.cancel_pointer_interaction(ctx);
            return EventPropagation::Stop;
        }
        if event.is_pointer_event(PointerPhase::Leave) {
            self.cancel_header_press(ctx);
            self.update_header_hover(ctx, event);
            ctx.set_cursor(
                self.resizing_split
                    .as_ref()
                    .map_or(crate::core::CursorIcon::Default, |resize| {
                        Self::direction_cursor(resize.direction)
                    }),
            );
            return EventPropagation::Continue;
        }
        let local = self.local_pointer_event(event);
        let event = local.as_ref().unwrap_or(event);
        self.update_header_hover(ctx, event);
        let propagation = self
            .dispatch_header_event(ctx, event)
            .unwrap_or_else(|| self.dispatch_event(event));
        let cursor = self.resize_cursor_for_event(event);
        if let Some(cursor) = cursor {
            ctx.set_cursor(cursor);
        }
        if propagation == EventPropagation::Stop {
            if event.is_primary_pointer_event(PointerPhase::Down)
                && (self.pending_tab_drag.is_some()
                    || self.dragging_panel.is_some()
                    || self.resizing_split.is_some())
            {
                if let Some(focus) = ctx.focused() {
                    ctx.request_focus(focus);
                }
                ctx.capture_pointer(self.interaction_id);
            }
            if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click)
            {
                ctx.release_pointer(self.interaction_id);
            }
            ctx.request_redraw();
        }
        // 已命中分隔条的hover形成真实输入边界，不能让相邻文字控件覆盖方向光标。
        if cursor.is_some() && event.is_pointer_event(PointerPhase::Move) {
            return EventPropagation::Stop;
        }

        propagation
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }
}
