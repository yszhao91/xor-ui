//! 文本光标和语言为表现元数据，更新不改变正文修订或触发全量页面投影。
use super::*;
impl EditorWorkbench {
    /// 按原文件读取表现方式；原source ACK发布不猜测当前活动页。
    pub fn text_document_presentation(&self, path: &str) -> Option<String> {
        self.read_state(|state| {
            state
                .text_documents
                .get(path)
                .map(|document| document.presentation.clone())
        })
    }

    /// 热实例回收后恢复当前文件视图；该元数据不进入作者历史。
    pub fn text_document_view_position(&self, path: &str) -> ((u32, u32), (f64, f64)) {
        self.read_state(|s| {
            s.text_documents
                .get(path)
                .map_or(((1, 1), (0.0, 0.0)), |d| (d.cursor, d.viewport))
        })
    }
    /// 滚动更新不改变正文或状态栏修订，避免每次滚动都复制文本。
    pub fn set_text_document_viewport(&self, path: &str, top: f64, left: f64) {
        if !top.is_finite() || !left.is_finite() {
            return;
        }
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path) {
                d.viewport = (top.max(0.0), left.max(0.0));
            }
        });
    }

    /// Monaco报告1基UTF-16光标坐标；仅更新所属文件的状态栏。
    pub fn set_text_document_cursor(&self, path: &str, line: u32, column: u32) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path)
                && d.cursor != (line, column)
            {
                d.cursor = (line.max(1), column.max(1));
                s.text_status_revision = s.text_status_revision.wrapping_add(1);
            }
        });
    }
    /// 文件提供者发布真实语言，不根据场景工具猜测代码类型。
    pub fn set_text_document_language(&self, path: &str, language: &str) {
        self.with_state(|s| {
            if let Some(d) = s.text_documents.get_mut(path)
                && d.language != language
            {
                d.language = language.into();
                s.text_status_revision = s.text_status_revision.wrapping_add(1);
            }
        });
    }
}
