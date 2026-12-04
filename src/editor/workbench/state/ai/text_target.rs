//! AI 正文的原视图身份与只读文字能力；不持有第二份消息或选区。
use super::AiTranscriptViewState;
use crate::core::{
    Component, ComponentId, ComponentTransform, EventCtx, EventPropagation, FocusRegistration,
    LayoutProps, Rect, TextEditState, Transform2D, UIRenderContext, UiEvent,
};

#[derive(Debug)]
pub(super) struct AiTranscriptEditTarget {
    id: ComponentId,
    transform: ComponentTransform,
    layout: LayoutProps,
    bounds: Rect,
}
impl Default for AiTranscriptEditTarget {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: Default::default(),
            layout: Default::default(),
            bounds: Default::default(),
        }
    }
}
impl Clone for AiTranscriptEditTarget {
    fn clone(&self) -> Self {
        // 克隆视图不能与原可见正文共享焦点身份。
        Self {
            id: ComponentId::new_v4(),
            transform: self.transform.clone(),
            layout: self.layout.clone(),
            bounds: self.bounds,
        }
    }
}
impl AiTranscriptViewState {
    /// 组件树仅配置真实可见正文的几何；布局来源仍是原 Chat 几何所有者。
    pub(in crate::editor::workbench) fn configure_edit_target(
        &mut self,
        bounds: Rect,
        parent: &Transform2D,
    ) {
        self.edit_target.bounds = bounds;
        self.edit_target.transform.set_position(bounds.x, bounds.y);
        self.edit_target.transform.update_world_transform(parent);
    }
    pub(in crate::editor::workbench) fn edit_target_id(&self) -> ComponentId {
        self.edit_target.id
    }
    /// 原会话切换使旧焦点/菜单恢复身份失效，不把旧命令转交新会话。
    pub(in crate::editor::workbench) fn renew_edit_target(&mut self) {
        self.edit_target.id = ComponentId::new_v4();
    }
    pub(super) fn edit_bounds(&self) -> Rect {
        self.edit_target.bounds
    }
    pub(super) fn text_drag_point(&self, event: &UiEvent) -> Option<crate::Point> {
        let point = self.edit_target.transform.event_point_to_local(event)?;
        Some(crate::Point::new(
            point.x + self.edit_target.bounds.x,
            point.y + self.edit_target.bounds.y,
        ))
    }
}
impl Component for AiTranscriptViewState {
    fn transform(&self) -> &ComponentTransform {
        &self.edit_target.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.edit_target.transform
    }
    fn layout_props(&self) -> &LayoutProps {
        &self.edit_target.layout
    }
    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.edit_target.layout
    }
    fn local_bounds(&self) -> Rect {
        let bounds = self.edit_target.bounds;
        Rect::new(0.0, 0.0, bounds.width, bounds.height)
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        let bounds = self.edit_target.bounds;
        (bounds.width > 0.0 && bounds.height > 0.0)
            .then(|| FocusRegistration::new(self.edit_target.id))
    }
    fn text_edit_state(&self) -> Option<TextEditState> {
        // 没有选区也明确拥有只读正文；禁用 Undo 不能回退到场景作者。
        Some(self.transcript_edit_state())
    }
    fn render_content(&mut self, _ctx: &mut UIRenderContext) {
        // 正文仍由原 Chat 时间线绘制，此组件只承接身份和事件。
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.cancel_text_drag(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if matches!(event, UiEvent::Blur(blur) if blur.target_id == self.edit_target.id.to_string())
            || matches!(event, UiEvent::Window(crate::core::WindowEvent::Unfocused))
        {
            self.cancel_text_drag(ctx);
            return EventPropagation::Continue;
        }
        if self.handle_text_drag(ctx, event) || self.dispatch_text_edit(ctx, event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

#[cfg(test)]
mod tests;
