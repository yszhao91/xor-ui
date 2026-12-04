//! 终端正文菜单引用原会话身份；停靠标签仍保留原布局菜单。
use super::*;
use crate::editor::workbench::context::WorkbenchContextTarget;
use crate::{ContextMenuItem, EventCtx, SemanticIcon};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn open_terminal_text_menu(
        &mut self,
        ctx: &mut EventCtx,
        point: Point,
        target: &WorkbenchContextTarget,
    ) -> bool {
        let WorkbenchContextTarget::Terminal(id) = target else {
            return false;
        };
        let items = self.read_state(|s| {
            let (active, view) = &s.terminal.entries[s.terminal.active];
            if active != id {
                return None;
            }
            ctx.request_focus(view.id());
            Some(vec![
                ContextMenuItem::new("terminal/copy", t("input.copy"))
                    .icon(SemanticIcon::Copy)
                    .shortcut("Ctrl+Shift+C")
                    .disabled(!view.has_text_selection()),
                ContextMenuItem::new("terminal/paste", t("input.paste"))
                    .icon(SemanticIcon::Paste)
                    .shortcut("Ctrl+V")
                    .disabled(!view.handle().connection_status().0),
                ContextMenuItem::separator(),
                ContextMenuItem::new("terminal/select_all", t("input.select_all"))
                    .icon(SemanticIcon::SelectAll),
            ])
        });
        if let Some(items) = items {
            self.open_host_context_menu(point, items);
            ctx.request_redraw();
        }
        true
    }

    pub(in crate::editor::workbench) fn handle_terminal_text_menu(
        &self,
        ctx: &mut EventCtx,
        key: &str,
        target: &WorkbenchContextTarget,
    ) -> bool {
        let WorkbenchContextTarget::Terminal(id) = target else {
            return false;
        };
        if !matches!(
            key,
            "terminal/copy" | "terminal/paste" | "terminal/select_all"
        ) {
            return false;
        }
        // 异步关闭/切换会话后，旧菜单不能作用于另一个 PTY 或向隐藏终端粘贴。
        if self.terminal_rect().is_some() {
            self.with_state(|s| {
                let index = s.terminal.active;
                let (active, view) = &mut s.terminal.entries[index];
                if active != id {
                    return;
                }
                ctx.request_focus(view.id());
                match key {
                    "terminal/copy" => view.copy_selected_text(ctx),
                    "terminal/select_all" => view.select_all_text(ctx),
                    "terminal/paste" if view.handle().connection_status().0 => {
                        ctx.request_clipboard_text()
                    }
                    _ => {}
                }
            });
        }
        ctx.request_redraw();
        true
    }
}

#[cfg(test)]
mod tests;
