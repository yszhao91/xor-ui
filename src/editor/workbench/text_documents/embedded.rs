//! 嵌入表面只保留有界选区范围及待执行意图；正文、保存与历史仍由原 Input 持有。
use super::*;
use crate::core::{EditCommand, TextEditState};
mod component;
mod ownership;
mod selection;
#[cfg(test)]
mod tests;

/// 嵌入正文的有界位置投影；一基 UTF-16 行列、原作者修订和实际差异侧共同限定目标。
/// 不保存选文或另一份正文，系统复制时才从原作者提取。
#[derive(Debug, Clone)]
pub struct EmbeddedTextSelection {
    pub token: u64,
    pub side: String,
    pub ranges: Vec<[u32; 4]>,
    pub revision: u64,
    pub eol: String,
    pub line_copy: bool,
    pub delete: bool,
}

/// 发往原嵌入表面的瞬时编辑意图；宿主必须复查文档身份及页面代次。
#[derive(Debug, Clone)]
pub struct EmbeddedTextEdit {
    pub path: String,
    pub identity: crate::ComponentId,
    pub selection: u64,
    pub side: String,
    pub command: &'static str,
    pub text: Option<String>,
}

impl TextDocumentView {
    fn embedded_edit_state(&self) -> TextEditState {
        if self.embedded_pending_history {
            return TextEditState::default();
        }
        let Some(selection) = self
            .embedded_selection
            .as_ref()
            .filter(|s| s.revision == self.revision)
        else {
            return TextEditState::default();
        };
        let editable = self.original.is_none() && !self.composing;
        let selected = ((selection.line_copy && !selection.ranges.is_empty())
            || selection
                .ranges
                .iter()
                .any(|r| (r[0], r[1]) != (r[2], r[3])))
            && !self.composing;
        TextEditState {
            undo: editable && self.input.can_undo_text(),
            redo: editable && self.input.can_redo_text(),
            cut: editable && selected,
            copy: selected,
            paste: editable,
            select_all: !self.composing,
            delete: editable && selection.delete,
        }
    }

    fn queue_embedded_edit(&mut self, command: &'static str, text: Option<String>) {
        if let Some(selection) = &self.embedded_selection
            && self.embedded_edits.len() < 32
        {
            self.embedded_edits.push(EmbeddedTextEdit {
                path: String::new(), // 由持有文档路径的工作台在排空时填写。
                identity: self.input.id(),
                selection: selection.token,
                side: selection.side.clone(),
                command,
                text,
            });
            if matches!(command, "undo" | "redo") {
                self.embedded_pending_history = true;
            }
        }
    }

    fn apply_embedded_edit(&mut self, ctx: &mut crate::core::EventCtx, command: EditCommand) {
        if !self.embedded_edit_state().enabled(command) {
            return;
        }
        match command {
            EditCommand::Copy | EditCommand::Cut => {
                let Some(selection) = &self.embedded_selection else {
                    return;
                };
                let source = if selection.side == "original" {
                    self.original.as_deref().unwrap_or("")
                } else {
                    self.input.value()
                };
                match selection::text(
                    source,
                    &selection.ranges,
                    &selection.eol,
                    selection.line_copy,
                ) {
                    Ok(text) => {
                        ctx.write_clipboard_text(text);
                        if matches!(&self.error, Some(TextDocumentError::Clipboard(_))) {
                            self.error = None;
                            self.revision = self.revision.wrapping_add(1);
                            // 只清除了本视图诊断，原正文未变，当前范围可继续完成同次 Cut。
                            if let Some(s) = self.embedded_selection.as_mut() {
                                s.revision = self.revision;
                            }
                        }
                    }
                    Err(reason) => {
                        self.error = Some(TextDocumentError::Clipboard(match reason {
                            selection::SelectionError::TooLarge => {
                                "editor.clipboard.selection_limit"
                            }
                            selection::SelectionError::Invalid => {
                                "editor.clipboard.selection_invalid"
                            }
                        }));
                        self.revision = self.revision.wrapping_add(1);
                        self.embedded_selection = None;
                        ctx.request_redraw();
                        return;
                    }
                }
                if command == EditCommand::Cut {
                    self.queue_embedded_edit("cut", None);
                }
            }
            EditCommand::Paste => ctx.request_clipboard_text(),
            EditCommand::Undo => self.queue_embedded_edit("undo", None),
            EditCommand::Redo => self.queue_embedded_edit("redo", None),
            EditCommand::SelectAll => self.queue_embedded_edit("select_all", None),
            EditCommand::Delete => self.queue_embedded_edit("delete", None),
        }
        ctx.request_redraw();
    }
}

impl EditorWorkbench {
    /// 过期投影只能失效，不能继续用旧范围读取后来修改的正文。
    pub fn clear_embedded_text_selection(&self, path: &str) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.embedded_selection = None;
            }
        });
    }
    /// 页面已校验路径、代次和单调消息序号；只接收当前可见原文档的选文投影。
    pub fn set_embedded_text_selection(
        &self,
        path: &str,
        selection: EmbeddedTextSelection,
    ) -> bool {
        if !self.visible_panel_keys().contains(&panel_key(path)) {
            return false;
        }
        self.with_state(|s| {
            let Some(d) = s.text_documents.get_mut(path).filter(|d| d.embedded) else {
                return false;
            };
            if selection.revision != d.revision
                || selection.ranges.len() > 10000
                || !matches!(selection.eol.as_str(), "\n" | "\r\n")
            {
                d.embedded_selection = None;
                return false;
            }
            if !matches!(selection.side.as_str(), "modified" | "original")
                || (selection.side == "original" && d.original.is_none())
                || d.embedded_selection
                    .as_ref()
                    .is_some_and(|s| s.token >= selection.token)
            {
                return false;
            }
            d.embedded_selection = Some(selection);
            true
        })
    }

    /// 键盘/页面右键意图必须匹配当前选区，不能在后台作用到后来打开的作者。
    pub fn embedded_text_selection_matches(&self, path: &str, token: u64) -> bool {
        self.read_state(|s| {
            s.text_documents.get(path).is_some_and(|d| {
                d.embedded
                    && d.embedded_selection
                        .as_ref()
                        .is_some_and(|s| s.token == token && s.revision == d.revision)
            })
        }) && self.visible_panel_keys().contains(&panel_key(path))
    }
}
