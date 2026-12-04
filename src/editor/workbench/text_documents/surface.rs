//! 嵌入编辑器的几何与作者桥。位置来自原Dock，正文与撤销仍归原Input。
use super::*;
/// 当前可见文档内容表面，不包含正文，低频同步不复制文本。
#[derive(Debug, Clone)]
pub struct EditorTextSurface {
    pub path: String,
    pub identity: crate::ComponentId,
    pub bounds: Rect,
    pub revision: u64,
    pub presentation: String,
}
impl EditorWorkbench {
    /// 原作者及表现修订；用于校验异步选区，没有另一份正文版本。
    pub fn text_document_revision(&self, path: &str) -> Option<u64> {
        self.read_state(|s| s.text_documents.get(path).map(|d| d.revision))
    }
    /// 原Input的本地写代次；仅与原scope/Input/Tab组合用于异步文件回执。
    /// 不替代表现修订、正文作者或WebView页面静默资格。
    pub fn text_document_content_generation(&self, path: &str) -> Option<u64> {
        self.read_state(|state| {
            state
                .text_documents
                .get(path)
                .map(|document| document.input.content_generation())
        })
    }
    /// 只投影原作者的历史可用性；页面不维护另一份可撤销历史。
    pub fn text_document_history_state(&self, path: &str) -> (bool, bool) {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .filter(|d| d.original.is_none())
                .map(|d| (d.input.can_undo_text(), d.input.can_redo_text()))
                .unwrap_or_default()
        })
    }
    /// 同路径关闭重开也产生新身份，旧页面消息不能写入新作者。
    pub fn text_document_surface_identity(&self, path: &str) -> Option<crate::ComponentId> {
        self.read_state(|s| s.text_documents.get(path).map(|d| d.input.id()))
    }

    /// 只读差异不提供保存、格式化或作者历史。
    pub fn is_text_document_readonly(&self, path: &str) -> bool {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .is_some_and(|d| d.original.is_some())
        })
    }

    /// 已净化的宿主错误显示在嵌入编辑器底部，不被原生子窗口遮挡。
    pub fn text_document_surface_error(&self, path: &str) -> Option<String> {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .and_then(|d| d.error.as_ref().map(|e| e.message().into_owned()))
        })
    }

    /// Git比较拥有独立只读标签，无法覆盖原工作文件或加入作者撤销。
    pub fn open_text_document_diff(&mut self, path: &str, original: String, content: String) {
        self.open_text_document(path, content);
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.original = Some(original);
                d.input.config.read_only = true;
                d.revision = d.revision.wrapping_add(1);
            }
        });
    }
    /// 原始侧只在文档修订变化时传输，普通后台泵不复制正文。
    pub fn text_document_diff_original(&self, path: &str) -> Option<String> {
        self.read_state(|s| s.text_documents.get(path).and_then(|d| d.original.clone()))
    }

    /// 同一个Dock树允许多个分栏，宿主只为可见文本创建内容表面。
    pub fn text_document_surfaces(&self) -> Vec<EditorTextSurface> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .filter_map(|(key, rect)| {
                let path = key.strip_prefix("text:")?;
                self.read_state(|s| {
                    s.text_documents.get(path).map(|d| EditorTextSurface {
                        path: path.into(),
                        identity: d.input.id(),
                        bounds: Self::dock_content_rect(rect),
                        revision: d.revision,
                        presentation: d.presentation.clone(),
                    })
                })
            })
            .collect()
    }
    /// 只读原作者的嵌入声明；不代表JS存在或静默，宿主仍须核真实View。
    pub fn text_document_embedded(&self, path: &str) -> Option<bool> {
        self.read_state(|state| {
            state
                .text_documents
                .get(path)
                .map(|document| document.embedded)
        })
    }
    /// 只有原生WebView成功创建后才隐藏回退输入；失败时不丢失编辑入口。
    pub fn set_text_document_embedded(&self, path: &str, embedded: bool) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                if embedded && !d.embedded && d.input.has_ime_preedit() {
                    return;
                }
                d.embedded = embedded;
                if !embedded {
                    d.embedded_pending_history = false;
                    d.embedded_selection = None;
                    d.embedded_edits.clear();
                }
            }
        });
    }
    /// 初次 WebView 就绪不能打断回退输入正在提交的原生 IME 组合。
    pub fn text_document_native_composing(&self, path: &str) -> bool {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .is_some_and(|d| !d.embedded && d.input.has_ime_preedit())
        })
    }
    /// 组合输入期间保留原作者，宿主不可关闭正在提交的文档。
    pub fn set_text_document_composing(&self, path: &str, composing: bool) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.composing = composing;
                if composing {
                    d.embedded_pending_history = false;
                    d.embedded_edits.clear();
                }
            }
        });
    }
    /// 页面输入采用2MiB预算；外部自动化的64KiB契约保持独立。
    pub fn edit_embedded_text_document(
        &mut self,
        path: &str,
        expected: &str,
        content: &str,
    ) -> Result<bool, String> {
        self.replace_text_document_buffer(path, expected, content, 2 * 1024 * 1024)
    }
    /// 浏览器Undo/Redo回到原文件历史。
    pub fn embedded_text_document_history(
        &mut self,
        path: &str,
        expected: &str,
        redo: bool,
    ) -> Result<bool, String> {
        let result = self.text_document_history(path, expected, redo, 2 * 1024 * 1024);
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.embedded_pending_history = false;
            }
        });
        result
    }
    /// 保存和关闭复用原项目写入队列、磁盘冲突检查及未保存确认。
    pub fn embedded_text_document_action(&mut self, path: &str, action: &str) {
        match action {
            "save" => self.queue_text_save(path, false),
            "close" => self.request_text_close(path),
            _ => {}
        }
    }
    /// Markdown代码/预览/并排是同一文档的表现状态。
    pub fn set_text_document_presentation(&self, path: &str, mode: &str) -> bool {
        if !["code", "preview", "split"].contains(&mode) {
            return false;
        }
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.presentation = mode.into();
                d.revision = d.revision.wrapping_add(1);
                true
            } else {
                false
            }
        })
    }
    /// 原生子窗口不能盖住工作台菜单和对话框。
    pub fn embedded_text_surface_allowed(&self) -> bool {
        !(self.dock_layout.is_dragging_panel()
            || self.visible_menu_open()
            || self.context_menu.is_open()
            || self.asset_picker.is_open()
            || self.picker.is_open()
            || self.prompt_dialog.is_open()
            || self.command_palette.is_open()
            || self.document_close_dialog.is_open())
    }
}
