//! 可复用资源引用字段：只显示引用与预览、产生选择/定位/清空意图，不访问资源系统。
use crate::{
    AssetPreview, AssetReference, Component, ComponentId, ComponentTransform, EventCtx,
    EventPropagation, FocusRegistration, KeyCode, LayoutProps, Point, PointerPhase, Rect,
    SemanticIcon, UIRenderContext, UiEvent, impl_component_layout_props,
};
mod rendering;

/// 宿主执行资源发现和作者事务，字段本身不自动改变引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetFieldAction {
    Browse,
    Locate,
    Clear,
}

#[derive(Debug, Clone)]
pub struct AssetField {
    id: ComponentId,
    transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub reference: AssetReference,
    pub preview: Option<AssetPreview>,
    pub disabled: bool,
    pub size: (f32, f32),
    action: Option<AssetFieldAction>,
}
impl AssetField {
    /// 引用保持不透明的原身份；预览由宿主传入，组件不解码文件。
    pub fn new(reference: AssetReference) -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: Default::default(),
            layout_props: Default::default(),
            reference,
            preview: None,
            disabled: false,
            size: (240.0, 30.0),
            action: None,
        }
    }
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = (w.max(1.0), h.max(1.0));
        self
    }
    pub fn take_action(&mut self) -> Option<AssetFieldAction> {
        self.action.take()
    }
    /// 所有宿主使用同一按钮命中几何；窄字段优先保留浏览能力。
    pub fn action_at(&self, p: Point) -> Option<AssetFieldAction> {
        if self.disabled || !self.local_bounds().contains(p) {
            return None;
        }
        if self.reference.is_empty() {
            return Some(AssetFieldAction::Browse);
        }
        if self.size.0 >= 170.0 && self.button_rect(1).contains(p) {
            return Some(AssetFieldAction::Clear);
        }
        if self.size.0 >= 230.0 && self.button_rect(2).contains(p) {
            return Some(AssetFieldAction::Locate);
        }
        Some(AssetFieldAction::Browse)
    }
    fn button_rect(&self, index: usize) -> Rect {
        Rect::new(
            self.size.0 - 24.0 * (index + 1) as f32,
            2.0,
            22.0,
            (self.size.1 - 4.0).max(1.0),
        )
    }
    fn action_count(&self) -> usize {
        if self.reference.is_empty() {
            1
        } else if self.size.0 >= 230.0 {
            3
        } else if self.size.0 >= 170.0 {
            2
        } else {
            1
        }
    }
}
impl Component for AssetField {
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
    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.id))
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_field(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.disabled {
            return EventPropagation::Continue;
        }
        let action = if event.is_primary_pointer_event(PointerPhase::Click) {
            self.transform
                .event_point_to_local(event)
                .and_then(|p| self.action_at(p))
        } else if ctx.has_focus(self.id) && event.is_key_down(KeyCode::Enter) {
            Some(AssetFieldAction::Browse)
        } else if ctx.has_focus(self.id)
            && event.is_key_down(KeyCode::Delete)
            && !self.reference.is_empty()
        {
            Some(AssetFieldAction::Clear)
        } else {
            None
        };
        if let Some(action) = action {
            self.action = Some(action);
            ctx.request_focus(self.id);
            ctx.request_redraw();
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
