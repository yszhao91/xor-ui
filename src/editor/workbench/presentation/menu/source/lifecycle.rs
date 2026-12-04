//! 原真实Blur撤销来源；只有确切Palette的模态焦点交移可以保本次File手势。
use super::*;
impl EditorWorkbench {
    /// 原Runtime取消整棵交互树时撤销本次来源；不改变唯一FocusManager。
    pub(in crate::editor::workbench) fn cancel_menu_edit_source(&mut self) {
        let Some(source) = self.menu_edit_source.as_mut() else {
            return;
        };
        source.revoked = true;
        self.menu_edit_state = Some(match &source.kind {
            EditSourceKind::Text => MenuEditState::Text(TextEditState::default()),
            EditSourceKind::File(_) => MenuEditState::File(FileEditCapabilities::default()),
        });
        self.project_text_edit_menu_state();
    }
    pub(in crate::editor::workbench) fn revoke_menu_edit_source(
        &mut self,
        ctx: &EventCtx,
        event: &UiEvent,
    ) {
        let Some(source) = self.menu_edit_source.as_ref() else {
            return;
        };
        let source = source.clone();
        let palette_open = source.surface == Surface::Palette
            && self.command_palette.is_open()
            && ctx.is_overlay_open(source.overlay);
        let deferred = source.surface == Surface::Palette
            && matches!(event, UiEvent::Edit(_))
            && ctx.deferred_edit_origin() == Some(source.overlay);
        let lifecycle = matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_));
        let keep = if source.surface == Surface::Top {
            self.visible_menu_open()
        } else {
            palette_open || deferred || lifecycle
        };
        if !keep {
            self.menu_edit_source = None;
            return;
        }
        let real_blur = matches!(event, UiEvent::Blur(blur) if blur.target_id == source.target.to_string())
            && !palette_open;
        if real_blur || matches!(event, UiEvent::Window(crate::core::WindowEvent::Unfocused)) {
            self.menu_edit_source
                .as_mut()
                .expect("同分支原来源仍在")
                .revoked = true;
            self.menu_edit_state = Some(match source.kind {
                EditSourceKind::Text => MenuEditState::Text(TextEditState::default()),
                EditSourceKind::File(_) => MenuEditState::File(FileEditCapabilities::default()),
            });
            self.project_text_edit_menu_state();
        }
    }
}
