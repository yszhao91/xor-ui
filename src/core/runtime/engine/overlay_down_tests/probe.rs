//! 仅测原OverlayController及原组件树；观测计数不参与产品准入。
use super::*;

pub(super) struct Child {
    pub overlay: OverlayController,
    pub notices: usize,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    bounds: Rect,
    open: bool,
}
impl Child {
    fn new() -> Self {
        Self {
            overlay: OverlayController::new(),
            notices: 0,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            bounds: Rect::new(20., 20., 120., 80.),
            open: true,
        }
    }
}
impl Component for Child {
    crate::impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        self.bounds
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn render_content(&mut self, _ctx: &mut UIRenderContext) {}
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        self.overlay
            .reconcile(ctx, &mut self.open, self.bounds, false);
    }
    fn observe_consumed_overlay_down(&mut self, owner: ComponentId, event: &UiEvent) -> bool {
        if self.open
            && self.overlay.owner() == owner
            && event.pointer_phase() == Some(PointerPhase::Down)
            && event
                .pointer_position()
                .is_some_and(|point| self.bounds.contains(point))
        {
            self.notices += 1;
            true
        } else {
            false
        }
    }
}
pub(super) struct Tree {
    pub top: Child,
    pub bottom: Child,
    pub show_top: bool,
    pub normal_events: usize,
    transform: ComponentTransform,
    layout_props: LayoutProps,
}
impl Component for Tree {
    crate::impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0., 0., 500., 400.)
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn render_content(&mut self, _ctx: &mut UIRenderContext) {}
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        visitor(&mut self.bottom);
        if self.show_top {
            visitor(&mut self.top);
        }
    }
    fn handle_event(&mut self, _: &mut EventCtx, _: &UiEvent) -> EventPropagation {
        self.normal_events += 1;
        EventPropagation::Continue
    }
}
pub(super) fn tree(runtime: &mut UiRuntime) -> &mut Tree {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn runtime() -> UiRuntime {
    let mut runtime = UiRuntime::new(Tree {
        top: Child::new(),
        bottom: Child::new(),
        show_top: true,
        normal_events: 0,
        transform: ComponentTransform::default(),
        layout_props: LayoutProps::default(),
    });
    runtime.synchronize();
    runtime.render(&mut UIRenderContext::new_headless(500, 400, Theme::light()));
    runtime
}
