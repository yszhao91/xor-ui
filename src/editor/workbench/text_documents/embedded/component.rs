//! 同一文档组件的原生/嵌入表现；嵌入期间绝不把普通按键交给隐藏 Input。
use super::*;
use crate::core::{ClipboardEvent, EventCtx, FocusRegistration};

impl Component for TextDocumentView {
    fn transform(&self) -> &ComponentTransform {
        self.input.transform()
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        self.input.transform_mut()
    }
    fn layout_props(&self) -> &crate::core::LayoutProps {
        self.input.layout_props()
    }
    fn layout_props_mut(&mut self) -> &mut crate::core::LayoutProps {
        self.input.layout_props_mut()
    }
    fn local_bounds(&self) -> Rect {
        self.input.local_bounds()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        self.input.focus_registration()
    }
    fn text_edit_state(&self) -> Option<TextEditState> {
        if self.embedded {
            Some(self.embedded_edit_state())
        } else {
            self.input.text_edit_state()
        }
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if !self.embedded {
            self.input.visit_children_mut(visitor);
        }
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        if !self.embedded {
            self.input.cancel_pointer_interaction(ctx);
        }
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.embedded {
            self.input.render_content(ctx);
        }
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if !self.embedded {
            return self.input.handle_event(ctx, event);
        }
        if matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_)) {
            // 原作者沿同一个焦点生命周期，回退时不会遗留 focused 标记；
            // WebView 自己管理候选位置，不能发布隐藏 Input 的原生 IME 坐标。
            let result = self.input.handle_event(ctx, event);
            ctx.clear_ime_candidate_area();
            return result;
        }
        if !ctx.has_focus(self.input.id()) {
            return EventPropagation::Continue;
        }
        match event {
            UiEvent::Edit(command) => self.apply_embedded_edit(ctx, *command),
            UiEvent::Clipboard(ClipboardEvent::Copy) => {
                self.apply_embedded_edit(ctx, EditCommand::Copy)
            }
            UiEvent::Clipboard(ClipboardEvent::Cut) => {
                self.apply_embedded_edit(ctx, EditCommand::Cut)
            }
            UiEvent::Clipboard(ClipboardEvent::Paste(text)) => {
                if self.embedded_edit_state().paste && text.len() <= 2 * 1024 * 1024 {
                    self.queue_embedded_edit("paste", Some(text.clone()));
                }
            }
            _ => return EventPropagation::Continue,
        }
        EventPropagation::Stop
    }
}
