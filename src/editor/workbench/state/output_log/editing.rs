//! 日志正文只注册原会话的只读编辑目标；原面板仍唯一绘制与持有日志。
use super::*;
use crate::core::{
    ClipboardEvent, ComponentId, EditCommand, EventCtx, EventPropagation, FocusRegistration,
    TextEditState, UIRenderContext, UiEvent,
};
use crate::{Component, ComponentTransform, LayoutProps, Rect, Transform2D};

#[derive(Debug)]
pub(super) struct LogEditTarget {
    id: ComponentId,
    transform: ComponentTransform,
    layout: LayoutProps,
    bounds: Rect,
    has_rows: bool,
}
impl Default for LogEditTarget {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: Default::default(),
            layout: Default::default(),
            bounds: Rect::default(),
            has_rows: false,
        }
    }
}
impl Clone for LogEditTarget {
    fn clone(&self) -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: self.transform.clone(),
            layout: self.layout.clone(),
            bounds: self.bounds,
            has_rows: self.has_rows,
        }
    }
}
impl OutputLogSession {
    /// ID 属于原日志表面，不能与目录或 AI 的根身份共用。
    pub(in crate::editor::workbench) fn edit_target_id(&self) -> ComponentId {
        self.edit_target.id
    }
    /// 原查询是 Input 的作者值；这里只保存选区来源以拒绝筛选后的旧行号。
    pub(in crate::editor::workbench) fn configure_edit_target(
        &mut self,
        bounds: Rect,
        parent: &Transform2D,
        query: &str,
    ) {
        if self.selection.source_query != query {
            self.invalidate_selection();
            self.selection.source_query = query.to_owned();
        }
        self.edit_target.bounds = bounds;
        self.edit_target.transform.update_world_transform(parent);
        let has_rows = self.rows(query).next().is_some();
        self.edit_target.has_rows = has_rows;
    }
    pub(in crate::editor::workbench) fn dispatch_text_edit(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if matches!(event, UiEvent::Blur(value) if value.target_id == self.edit_target.id.to_string())
        {
            self.selection.dragging = false;
            ctx.release_pointer(self.edit_target.id);
            return EventPropagation::Stop;
        }
        if !ctx.has_focus(self.edit_target.id) {
            return EventPropagation::Continue;
        }
        let command = match event {
            UiEvent::Edit(command) => Some(*command),
            UiEvent::Clipboard(ClipboardEvent::Copy) => Some(EditCommand::Copy),
            UiEvent::Clipboard(_) | UiEvent::Text(_) | UiEvent::Ime(_) => {
                return EventPropagation::Stop;
            }
            UiEvent::Keyboard(key) if key.is_down() && (key.ctrl || key.meta) && !key.alt => {
                match key.key {
                    crate::KeyCode::C => Some(EditCommand::Copy),
                    crate::KeyCode::A => Some(EditCommand::SelectAll),
                    crate::KeyCode::X
                    | crate::KeyCode::V
                    | crate::KeyCode::Z
                    | crate::KeyCode::Y => return EventPropagation::Stop,
                    _ => None,
                }
            }
            UiEvent::Keyboard(key)
                if key.is_down()
                    && matches!(
                        key.key,
                        crate::KeyCode::Delete | crate::KeyCode::Backspace | crate::KeyCode::F2
                    ) =>
            {
                return EventPropagation::Stop;
            }
            _ => None,
        };
        if let Some(command) = command {
            if self
                .text_edit_state()
                .is_some_and(|state| state.enabled(command))
            {
                let query = self.selection.source_query.clone();
                match command {
                    EditCommand::Copy => {
                        if let Some(text) = self.selected_text(&query) {
                            ctx.write_clipboard_text(text);
                        }
                    }
                    EditCommand::SelectAll => self.select_all(&query),
                    _ => {}
                }
                ctx.request_redraw();
            }
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }
}
impl Component for OutputLogSession {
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
        self.edit_target.bounds
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn render_content(&mut self, _: &mut UIRenderContext) {}
    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.edit_target.id))
    }
    fn text_edit_state(&self) -> Option<TextEditState> {
        Some(TextEditState {
            copy: self.selection.range().0 != self.selection.range().1,
            select_all: self.edit_target.has_rows,
            ..Default::default()
        })
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.dispatch_text_edit(ctx, event)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.selection.dragging = false;
        ctx.release_pointer(self.edit_target.id);
    }
}
