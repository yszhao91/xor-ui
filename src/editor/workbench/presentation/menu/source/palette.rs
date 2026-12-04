//! Palette只经原Core同栈Overlay收据执行File；普通后续Edit不能重放旧来源。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn capture_palette_file_source(&mut self, ctx: &EventCtx) {
        self.menu_edit_source = self
            .new_edit_source(ctx, Surface::Palette)
            .filter(|source| matches!(&source.kind, EditSourceKind::File(_)));
    }
    pub(in crate::editor::workbench) fn cancel_palette_file_source(&mut self) {
        if self
            .menu_edit_source
            .as_ref()
            .is_some_and(|source| source.surface == Surface::Palette)
        {
            self.menu_edit_source = None;
        }
    }
    pub(in crate::editor::workbench) fn dispatch_file_menu_edit(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let UiEvent::Edit(command) = event else {
            return false;
        };
        if let Some(source) = self.menu_edit_source.clone() {
            let EditSourceKind::File(target) = &source.kind else {
                return false;
            };
            // 认得File来源就消费，资格失败不能转为CAD/场景历史。
            self.menu_edit_source = None;
            if source.surface == Surface::Palette
                && ctx.deferred_edit_origin() == Some(source.overlay)
                && self.source_edit_state(ctx, &source).enabled(*command)
            {
                self.apply_file_edit_target(ctx, *command, target);
            }
            return true;
        }
        if ctx.deferred_edit_origin().is_some() && ctx.focused() == Some(self.component_id) {
            // 原File来源已撤去的旧Overlay收据，不可重新捕获后来选择作为替代来源。
            return true;
        }
        // 没有旧手势时，直接Edit仍只作用原Runtime当前真实文件焦点。
        if ctx.focused() == Some(self.component_id)
            && let Some(target) = self.capture_file_edit_target()
        {
            self.apply_file_edit_target(ctx, *command, &target);
            return true;
        }
        false
    }
}
