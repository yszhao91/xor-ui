//! UTF-8文件编辑视图：沿原Input提供选择、IME、剪贴板与编辑历史。
use super::*;
use crate::Input;
use std::collections::BTreeMap;
mod authoring;
mod close;
#[cfg(test)]
mod file_change_tests;
mod file_changes;
pub use close::{EditorSavedTextCloseQualification, EditorTextCloseRequest};
mod embedded;
mod error;
mod events;
#[cfg(test)]
mod native_revision_tests;
use error::TextDocumentError;
mod status;
mod surface;
#[cfg(test)]
mod surface_tests;
mod tools;
pub use embedded::{EmbeddedTextEdit, EmbeddedTextSelection};
pub use surface::EditorTextSurface;
#[cfg(test)]
mod tests;
#[derive(Debug, Clone)]
pub(super) struct TextDocumentView {
    pub input: Input,
    pub embedded: bool,
    pub embedded_selection: Option<EmbeddedTextSelection>,
    pub embedded_edits: Vec<EmbeddedTextEdit>,
    pub embedded_pending_history: bool,
    pub composing: bool,
    pub revision: u64,
    pub presentation: String,
    pub saved: String,
    pub original: Option<String>,
    pub cursor: (u32, u32),
    pub viewport: (f64, f64),
    pub language: String,
    pub error: Option<TextDocumentError>,
}
pub(super) type TextDocuments = BTreeMap<String, TextDocumentView>;
pub(super) fn panel_key(path: &str) -> String {
    format!("text:{path}")
}
pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, document: &mut TextDocumentView) {
    document.input.size = (rect.width, (rect.height - 24.0).max(0.0));
    document.input.transform_mut().set_position(rect.x, rect.y);
    document.input.update_transform(&Transform2D::identity());
    if document.embedded {
        return;
    }
    document.input.render(ctx);
    if let Some(error) = &document.error {
        panels::drawing::draw_label(
            ctx,
            &error.message(),
            rect.x + 8.0,
            rect.bottom() - 12.0,
            12.0,
            ctx.theme.colors.error,
        );
    }
}
impl EditorWorkbench {
    /// 打开真实文件；已打开的编辑缓冲不被重新读取覆盖。
    pub fn open_text_document(&mut self, path: &str, content: String) {
        self.with_state(|s| {
            s.text_documents.entry(path.into()).or_insert_with(|| {
                let mut config = crate::InputConfig::new().value(&content);
                config.input_type = crate::InputType::Textarea;
                config.variant = crate::InputVariant::Borderless;
                config.max_length = Some(2 * 1024 * 1024);
                config.style = Some(StyleProps::new().font_size(13.0));
                TextDocumentView {
                    input: Input::new(config),
                    embedded: false,
                    embedded_selection: None,
                    embedded_edits: Vec::new(),
                    embedded_pending_history: false,
                    composing: false,
                    revision: 0,
                    presentation: "code".into(),
                    saved: content,
                    original: None,
                    cursor: (1, 1),
                    viewport: (0.0, 0.0),
                    language: "plaintext".into(),
                    error: None,
                }
            });
        });
        self.activate_text_document_context(path);
        let key = panel_key(path);
        if !self.dock_layout.contains_tab_key(&key) {
            self.attach_in_region(
                DockPanelTab::new(&key, path.rsplit('/').next().unwrap_or(path)).with_icon(
                    crate::file_icon_key(
                        path,
                        false,
                        false,
                        crate::current_theme().colors.text_primary[0] < 0.5,
                    ),
                ),
                workspace::view_regions::ViewRegion::Editor,
            );
        }
        self.dock_layout.activate_tab_by_key(&key);
        self.dock_layout.layout();
    }
    /// 有界作者摘要；不复制正文、输入历史或建立第二份文件状态。
    pub fn text_document_metadata(&self, offset: usize, limit: usize) -> Vec<EditorSceneDocument> {
        self.read_state(|s| {
            s.text_documents
                .iter()
                .skip(offset)
                .take(limit.min(256))
                .map(|(path, d)| {
                    EditorSceneDocument::new(
                        panel_key(path),
                        path.rsplit('/').next().unwrap_or(path),
                        path,
                        d.input.config.value != d.saved,
                    )
                })
                .collect()
        })
    }

    /// 原Dock树的当前可见面板；宿主不读取私有布局或建立第二位置真相。
    pub fn visible_panel_keys(&self) -> Vec<String> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .map(|(key, _)| key)
            .take(256)
            .collect()
    }

    /// 只提交当前输入与原磁盘基线，不复制第二编辑历史。
    pub fn text_document_snapshot(&self, path: &str) -> Option<(String, String)> {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .map(|d| (d.input.config.value.clone(), d.saved.clone()))
        })
    }
    pub fn unsaved_text_documents(&self) -> Vec<String> {
        self.read_state(|s| {
            s.text_documents
                .iter()
                .filter(|(_, d)| d.input.config.value != d.saved)
                .map(|(p, _)| p.clone())
                .collect()
        })
    }
    pub fn publish_text_saved(&mut self, path: &str, content: &str) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.saved = content.into();
                d.error = None;
            }
        });
        self.refresh_text_title(path);
    }
    pub fn publish_text_error(&self, path: &str, error: String) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.error = Some(TextDocumentError::Host(error));
                d.embedded_pending_history = false;
                d.embedded_edits.clear();
                d.revision = d.revision.wrapping_add(1);
            }
        });
    }
    pub fn close_text_document(&mut self, path: &str) {
        self.with_state(|s| {
            s.text_documents.remove(path);
        });
        self.dock_layout.take_tab_by_key(&panel_key(path));
        self.dock_layout.layout();
    }
    fn refresh_text_title(&mut self, path: &str) {
        self.with_state(|s| {
            s.text_status_revision = s.text_status_revision.wrapping_add(1);
            if let Some(d) = s.text_documents.get_mut(path) {
                d.revision = d.revision.wrapping_add(1);
                d.embedded_selection = None;
            }
        });
        let dirty = self.read_state(|s| {
            s.text_documents
                .get(path)
                .is_some_and(|d| d.input.config.value != d.saved)
        });
        self.dock_layout.set_tab_label(
            &panel_key(path),
            &format!(
                "{}{}",
                path.rsplit('/').next().unwrap_or(path),
                if dirty { " ●" } else { "" }
            ),
        );
    }
}
