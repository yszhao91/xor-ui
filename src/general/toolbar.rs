//! 共享工具栏组件的装配与生命周期。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;

mod activation;
#[cfg(test)]
mod activation_tests;
#[cfg(test)]
mod behavior_tests;
mod flow;
mod geometry;
mod group_interaction;
#[cfg(test)]
mod group_interaction_tests;
mod group_span;
mod grouping;
mod groups;
mod interaction;
mod item_rendering;
mod keyboard;
mod model;
mod named_icons;
mod rendering;
mod ribbon;
mod semantics;
#[cfg(test)]
mod tests;
mod types;
mod vertical;
pub use groups::{ToolbarGroupFallback, ToolbarGroupPresentation, ToolbarGroupStyle};
pub use semantics::{ToolbarActionRole, ToolbarActionSemantics};
pub use types::*;

#[derive(Debug, Clone)]
/// 共享工具栏；动作按稳定键导出，由宿主负责执行。
pub struct Toolbar {
    pub config: ToolbarConfig,
    pub items: Vec<ToolbarItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    focus_id: crate::ComponentId,
    focused_key: Option<String>,
    has_focus: bool,
    viewport: Option<Rect>,
    tooltips_allowed: bool,
    keyboard_hint: bool,
    hovered_key: Option<String>,
    pressed_key: Option<String>,
    clicked_key: Option<String>,
    /// 某些宿主在 Up 后还派发 Click；一次手势只能产生一个动作。
    completed_press_key: Option<String>,
}

impl Component for Toolbar {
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

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        self.config
            .keyboard_navigation
            .then(|| crate::core::FocusRegistration::new(self.focus_id))
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_toolbar(ctx);
        if self.config.show_tooltips {
            self.render_action_tooltip(ctx);
        }
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.handle_keyboard(ctx, event) {
            return EventPropagation::Stop;
        }
        self.handle_toolbar_event(ctx, event)
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut crate::core::EventCtx) {
        let cancelled = self.cancel_pending_activation();
        let hovered = self.hovered_key.take().is_some();
        if cancelled || hovered {
            ctx.request_redraw();
        }
    }

    fn clear_hover_state(&mut self, ctx: &mut crate::core::EventCtx) {
        // 保留原Leave同时清除按压的语义，避免离开窗口后留下按压背景。
        if self.config.show_tooltips && self.tooltip_key().is_some() {
            ctx.request_redraw();
        }
        self.tooltips_allowed = false;
        self.cancel_pointer_interaction(ctx);
    }
}

#[cfg(test)]
mod group_behavior_tests;

#[cfg(test)]
mod gesture_reflow_tests;

#[cfg(test)]
mod hit_path_tests;

#[cfg(test)]
mod streaming_hit_tests;

#[cfg(test)]
#[path = "toolbar/tooltip_redraw_tests.rs"]
mod tooltip_redraw_tests;
