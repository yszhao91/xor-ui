//! Select原Component接口与运行时生命周期。
use super::*;

impl Component for Select {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        (!self.config.disabled).then(|| crate::core::FocusRegistration::new(self.component_id))
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        self.overlay.set_owner(self.component_id);
        if self.config.disabled {
            self.close_popup(ctx);
            self.state = SelectState::Disabled;
        }
        let bounds = self.overlay_bounds();
        let disabled = self.config.disabled;
        if self
            .overlay
            .reconcile(ctx, &mut self.is_open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.hovered_index = None;
            self.state = SelectState::Normal;
        }
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.close_popup(ctx);
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.control_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_local_content(ctx);
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.dispatch_select_event(ctx, event) {
            // 按需绘制的原生窗口必须刷新候选高亮、搜索和指针交互，不能等作者值提交。
            ctx.request_redraw();
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
