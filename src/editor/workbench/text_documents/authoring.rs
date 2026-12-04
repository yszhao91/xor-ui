//! 共享原Input作者：一次外部编辑就是一条原子历史，不直接重绑定value。
use super::*;
use unicode_segmentation::UnicodeSegmentation;
const MAX_TEXT_BYTES: usize = 64 * 1024;

impl EditorWorkbench {
    /// 同一Writer的保存规范化并入原编辑历史；并发输入或IME保留当前正文。
    pub fn reconcile_text_document_save(&mut self, path: &str, expected: &str, content: &str) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path)
                && d.original.is_none()
                && !d.composing
            {
                d.input.reconcile_saved_text(expected, content);
            }
        });
        self.refresh_text_title(path);
    }
    /// 显式读取已打开缓冲；正文和基线都在传输前校验字节预算。
    pub fn read_text_document_buffer(
        &self,
        path: &str,
    ) -> Result<(String, String, Option<String>), String> {
        self.read_state(|s| {
            let d = s
                .text_documents
                .get(path)
                .ok_or_else(|| crate::t("editor.documents.buffer_missing"))?;
            if d.input.value().len() > MAX_TEXT_BYTES || d.saved.len() > MAX_TEXT_BYTES {
                return Err(crate::t("editor.documents.text_limit"));
            }
            Ok((
                d.input.value().into(),
                d.saved.clone(),
                d.error.as_ref().map(|e| e.message().into_owned()),
            ))
        })
    }

    /// 按当前内容比较并替换原字素范围；保留同一个撤销栈。
    pub fn edit_text_document_buffer(
        &mut self,
        path: &str,
        expected: &str,
        content: &str,
    ) -> Result<bool, String> {
        if self.read_state(|s| s.text_documents.get(path).is_some_and(|d| d.composing)) {
            return Err(crate::t("editor.documents.finish_ime"));
        }
        self.replace_text_document_buffer(path, expected, content, MAX_TEXT_BYTES)
    }

    pub(super) fn replace_text_document_buffer(
        &mut self,
        path: &str,
        expected: &str,
        content: &str,
        limit: usize,
    ) -> Result<bool, String> {
        if content.len() > limit || expected.len() > limit {
            return Err(crate::t("editor.documents.text_limit"));
        }
        let changed = self.with_state(|s| {
            let d = s
                .text_documents
                .get_mut(path)
                .ok_or_else(|| crate::t("editor.documents.buffer_missing"))?;
            if d.original.is_some() {
                return Err("Git差异是只读文档".into());
            }
            if d.input.value() != expected {
                return Err(crate::t("editor.documents.buffer_conflict"));
            }
            if d.input.has_ime_preedit() {
                return Err(crate::t("editor.documents.finish_ime"));
            }
            if d.input.value() == content {
                return Ok(false);
            }
            let end = d.input.value().graphemes(true).count();
            d.input
                .replace_grapheme_range(0, end, content)
                .map_err(str::to_owned)?;
            d.error = None;
            Ok(true)
        })?;
        self.refresh_text_title(path);
        Ok(changed)
    }

    /// 显式目标的本地历史；不同文件和领域的历史不共享。
    pub fn apply_text_document_history(
        &mut self,
        path: &str,
        expected: &str,
        redo: bool,
    ) -> Result<bool, String> {
        self.text_document_history(path, expected, redo, MAX_TEXT_BYTES)
    }

    pub(super) fn text_document_history(
        &mut self,
        path: &str,
        expected: &str,
        redo: bool,
        limit: usize,
    ) -> Result<bool, String> {
        if expected.len() > limit {
            return Err(crate::t("editor.documents.text_limit"));
        }
        let changed = self.with_state(|s| {
            let d = s
                .text_documents
                .get_mut(path)
                .ok_or_else(|| crate::t("editor.documents.buffer_missing"))?;
            if d.original.is_some() {
                return Err("Git差异是只读文档".into());
            }
            if d.input.value() != expected {
                return Err(crate::t("editor.documents.buffer_conflict"));
            }
            if d.input.has_ime_preedit() {
                return Err(crate::t("editor.documents.finish_ime"));
            }
            if d.composing {
                return Err(crate::t("editor.documents.finish_ime"));
            }
            Ok(if redo {
                d.input.redo_text()
            } else {
                d.input.undo_text()
            })
        })?;
        self.refresh_text_title(path);
        Ok(changed)
    }
}
