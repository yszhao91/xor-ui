//! 诊断归原文档视图；剪贴板成功不能清除宿主的保存/作者冲突错误。
use std::borrow::Cow;
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) enum TextDocumentError {
    Host(String),
    Lifecycle(String),
    Clipboard(&'static str),
}
impl TextDocumentError {
    pub(super) fn message(&self) -> Cow<'_, str> {
        match self {
            Self::Host(message) | Self::Lifecycle(message) => Cow::Borrowed(message),
            Self::Clipboard(key) => Cow::Owned(crate::t(key)),
        }
    }
}
