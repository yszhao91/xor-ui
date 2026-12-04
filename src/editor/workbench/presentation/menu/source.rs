//! 原菜单/Palette的一次来源；File与文字能力分开，焦点仍只归原FocusManager。
use super::super::super::*;
use crate::core::{ComponentId, EditCommand, EventCtx, OverlayId, TextEditState};
use crate::editor::workbench::project_browser::edit_target::{
    FileEditCapabilities, FileEditTarget,
};
#[path = "source/lifecycle.rs"]
mod lifecycle;
#[path = "source/palette.rs"]
mod palette;

#[derive(Clone, Copy, Debug)]
pub(in crate::editor::workbench) enum MenuEditState {
    Text(TextEditState),
    File(FileEditCapabilities),
}
impl MenuEditState {
    pub(in crate::editor::workbench) fn enabled(self, command: EditCommand) -> bool {
        match self {
            Self::Text(state) => state.enabled(command),
            Self::File(state) => state.enabled(command),
        }
    }
}
#[derive(Clone, Debug)]
enum EditSourceKind {
    Text,
    File(FileEditTarget),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Surface {
    Top,
    Palette,
}

/// 只证明一次原手势，不保存另一份焦点、文件作者或事务队列。
#[derive(Clone, Debug)]
pub(in crate::editor::workbench) struct MenuEditSource {
    target: ComponentId,
    overlay: OverlayId,
    surface: Surface,
    revoked: bool,
    kind: EditSourceKind,
}
impl EditorWorkbench {
    /// 已签发的原文件菜单手势保住原焦点目标，不能借另一宿主的目录焦点注销它。
    /// Overlay关闭后同栈Edit尚未消费时也使用同一收据；不另存焦点或文件身份。
    pub(in crate::editor::workbench) fn keeps_original_file_menu_focus_target(&self) -> bool {
        self.menu_edit_source.as_ref().is_some_and(|source| {
            !source.revoked
                && source.target == self.component_id
                && matches!(&source.kind, EditSourceKind::File(target) if self.file_edit_target_valid(target))
        })
    }
    fn new_edit_source(&mut self, ctx: &EventCtx, surface: Surface) -> Option<MenuEditSource> {
        let target = ctx.focused()?;
        let kind = if crate::core::editing::state_for_target(self, target).is_some() {
            EditSourceKind::Text
        } else if target == self.component_id {
            EditSourceKind::File(self.capture_file_edit_target()?)
        } else {
            return None;
        };
        Some(MenuEditSource {
            target,
            overlay: if surface == Surface::Top {
                self.menu.overlay_id()
            } else {
                self.command_palette.overlay_id()
            },
            surface,
            revoked: false,
            kind,
        })
    }
    fn source_edit_state(&mut self, ctx: &EventCtx, source: &MenuEditSource) -> MenuEditState {
        let overlay = if source.surface == Surface::Top {
            self.menu.overlay_id()
        } else {
            self.command_palette.overlay_id()
        };
        let qualified =
            !source.revoked && source.overlay == overlay && ctx.focused() == Some(source.target);
        match &source.kind {
            EditSourceKind::Text => MenuEditState::Text(if qualified {
                crate::core::editing::state_for_target(self, source.target).unwrap_or_default()
            } else {
                TextEditState::default()
            }),
            EditSourceKind::File(target) => MenuEditState::File(if qualified {
                self.file_edit_capabilities(target)
            } else {
                FileEditCapabilities::default()
            }),
        }
    }
    pub(in crate::editor::workbench) fn edit_state_for_focus(
        &mut self,
        focused: Option<ComponentId>,
    ) -> Option<MenuEditState> {
        let id = focused?;
        if let Some(text) = crate::core::editing::state_for_target(self, id) {
            return Some(MenuEditState::Text(text));
        }
        (id == self.component_id)
            .then(|| self.capture_file_edit_target())
            .flatten()
            .map(|target| MenuEditState::File(self.file_edit_capabilities(&target)))
    }
    pub(in crate::editor::workbench) fn prepare_top_menu_text_state(
        &mut self,
        ctx: &EventCtx,
        was_open: bool,
    ) {
        if !was_open {
            self.menu_edit_source = self.new_edit_source(ctx, Surface::Top);
        }
        self.menu_edit_state = self
            .menu_edit_source
            .clone()
            .map(|source| self.source_edit_state(ctx, &source));
    }
    pub(in crate::editor::workbench) fn capture_top_menu_text_source(
        &mut self,
        _ctx: &EventCtx,
        was_open: bool,
    ) {
        if !was_open && self.menu.current_open_key().is_none() {
            self.menu_edit_source = None;
        }
    }
    /// 原顶菜单激活消费同一份来源；File失效或无能力也不落领域。
    pub(in crate::editor::workbench) fn apply_top_menu_result(
        &mut self,
        ctx: &mut EventCtx,
        clicked_key: Option<String>,
        open_key: Option<String>,
    ) {
        let source = self.menu_edit_source.clone();
        let mut blocked = false;
        if let Some(source) = source.as_ref()
            && let Some(key) = clicked_key.as_deref()
        {
            if let Some(command) = EditCommand::from_key(key) {
                blocked = !self.source_edit_state(ctx, source).enabled(command);
                if let EditSourceKind::File(target) = &source.kind {
                    self.menu_edit_source = None;
                    self.dispatch_action(EditorAction::SetOpenMenu(open_key));
                    self.menu_edit_state = None;
                    if !blocked {
                        self.apply_file_edit_target(ctx, command, target);
                    }
                    ctx.request_redraw();
                    return;
                }
            } else if key == "edit/duplicate" {
                blocked = true;
            }
        }
        if clicked_key.is_some() || open_key.is_none() {
            self.menu_edit_source = None;
        }
        self.apply_menu_result(ctx, if blocked { None } else { clicked_key }, open_key);
    }
}

#[cfg(test)]
#[path = "source/tests.rs"]
mod tests;
