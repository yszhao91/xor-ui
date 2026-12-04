//! 共用选择器焦点/弹层/指针生命周期与原子结果分发。
use super::*;

impl Component for AssetPicker {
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
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        self.open.then_some(self.id)
    }
    fn focus_registration(&self) -> Option<crate::FocusRegistration> {
        self.open.then_some(crate::FocusRegistration::new(self.id))
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if self.open {
            visitor(&mut self.search);
            visitor(&mut self.folder);
            visitor(&mut self.clear);
            visitor(&mut self.cancel);
            visitor(&mut self.confirm);
            visitor(&mut self.import);
        }
    }
    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        if changed {
            self.configure_controls();
        }
        changed
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.transform.local_rect_to_world(self.dialog_rect());
        if self.overlay.reconcile(ctx, &mut self.open, bounds, false) == OverlayTransition::Closed {
            self.scroll_drag = None;
            ctx.release_pointer(self.id);
        }
        self.synchronize_controls(ctx);
        self.process_buttons(ctx);
        if self.open && ctx.captured_pointer().is_none() {
            ctx.capture_pointer(self.id);
        }
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.scroll_drag = None;
        ctx.release_pointer(self.id);
    }
    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut EventCtx,
        _target: ComponentId,
        _event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        if matches!(
            _event,
            UiEvent::Text(_) | UiEvent::Ime(_) | UiEvent::Clipboard(_)
        ) {
            self.scroll = 0.0;
        }
        self.rebuild_visible();
        self.synchronize_controls(ctx);
        self.process_buttons(ctx);
        propagation
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }
        ctx.with_elevated_render_layer(RenderLayer::MODAL.z_index(), |ctx| {
            ctx.with_popup_clip(|ctx| self.render_picker(ctx))
        });
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.scroll_drag = None;
            ctx.release_pointer(self.id);
        }
        if !self.open {
            return EventPropagation::Continue;
        }
        self.handle_picker_event(ctx, event);
        EventPropagation::Stop
    }
}
