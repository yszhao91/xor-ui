//! 弹出菜单组件装配；真实窗口约束来自共享渲染上下文而非菜单自身尺寸。
use super::*;
impl Component for ContextMenu {
    impl_component_layout_props!();
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn observe_consumed_overlay_down(
        &mut self,
        owner: crate::ComponentId,
        event: &UiEvent,
    ) -> bool {
        if !self.open
            || self.overlay.owner() != owner
            || event.pointer_phase() != Some(PointerPhase::Down)
            || !self
                .transform
                .event_point_to_local(event)
                .is_some_and(|point| self.inside_menu_area(point))
        {
            return false;
        }
        self.opening_release_button = None;
        true
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.overlay_bounds();
        if self
            .overlay
            .reconcile(ctx, &mut self.open, bounds, self.items.is_empty())
            == OverlayTransition::Closed
        {
            self.clear_transients();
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
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let (dx, dy) = ctx.get_current_transform();
        self.viewport = Some(Rect::new(-dx, -dy, ctx.width as f32, ctx.height as f32));
        if !self.open {
            return;
        }
        ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
            ctx.with_popup_clip(|ctx| {
                let theme = ctx.theme.clone();
                for (depth, panel) in self.panels().into_iter().enumerate() {
                    render_menu_surface(
                        ctx,
                        panel.rect,
                        panel.items,
                        &panel.rows,
                        self.selection_path.get(depth).map(String::as_str),
                        &theme,
                    );
                    paint_popup_scrollbar(ctx, panel.rect, panel.scroll, panel.max_scroll, &theme);
                }
            });
        });
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let result = self.handle_popup_event(ctx, event);
        if self.open {
            let bounds = self.overlay_bounds();
            self.overlay.reconcile(ctx, &mut self.open, bounds, false);
        }
        result
    }
}
