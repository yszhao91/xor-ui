//! 通用命令面板按原职责拆分，沿同一业务状态。
use super::*;

impl Component for CommandPalette {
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
        self.panel_rect()
    }
    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        self.open
            .then(|| crate::core::FocusRegistration::new(self.overlay.owner()))
    }
    fn pointer_capture_registration(&self) -> Option<crate::core::ComponentId> {
        Some(self.overlay.owner())
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let mounted = ctx.is_overlay_open(self.overlay.id());
        let bounds = self.transform.local_rect_to_world(self.panel_rect());
        if self.overlay.reconcile(ctx, &mut self.open, bounds, false)
            == crate::core::OverlayTransition::Closed
        {
            self.close();
        }
        if self.open && !mounted {
            ctx.request_focus(self.overlay.owner());
        }
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.overlay.close(ctx, &mut self.open);
        self.close();
        ctx.release_pointer(self.overlay.owner());
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if self.open {
            ctx.with_elevated_render_layer(RenderLayer::MODAL.z_index(), |ctx| {
                self.render_panel(ctx)
            });
        }
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let propagation = self.dispatch_palette_event(ctx, event);
        self.reconcile_runtime_state(ctx);
        propagation
    }
}
