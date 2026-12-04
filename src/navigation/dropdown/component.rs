//! 触发器绘制和焦点装配；完整菜单绘制走原 ContextMenu 的窗口级弹层裁剪。
use super::*;
use crate::{FocusRegistration, TextAlign, TextBaseline};

impl Component for Dropdown {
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
        self.trigger_rect()
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        (!self.items.is_empty()).then(|| FocusRegistration::new(self.component_id))
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.popup);
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        self.sync_popup();
        self.popup.reconcile_runtime_state(ctx);
        self.focused = ctx.has_focus(self.component_id);
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.sync_popup();
        let rect = self.trigger_rect();
        let theme = ctx.theme.clone();
        let active = self.is_open() || self.trigger_hovered;
        let background = if active {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, background);
        let border = if self.focused {
            theme.colors.primary
        } else {
            theme.colors.border
        };
        ctx.stroke_rounded_rect(rect, 4.0, 1.0, border, None);
        let color = if self.items.is_empty() {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };
        // 标签只占图标左侧的正文区，长中文不会覆盖箭头或相邻按钮。
        ctx.push_clip(Rect::new(
            8.0,
            0.0,
            (rect.width - 40.0).max(0.0),
            rect.height,
        ));
        ctx.draw_text(
            &self.label,
            Point::new(12.0, rect.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            color,
            13.0,
        );
        ctx.pop_clip();
        let chevron = if self.is_open() {
            SemanticIcon::ChevronUp
        } else {
            SemanticIcon::ChevronDown
        };
        let _ = ctx.draw_semantic_icon(
            chevron,
            Point::new(rect.width - 24.0, rect.height / 2.0 - 6.0),
            12.0,
            color,
        );
        Component::render_content(&mut self.popup, ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.handle_dropdown_event(ctx, event)
    }
}
