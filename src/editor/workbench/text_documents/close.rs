//! 原关闭意图只携Input/Tab来源并复用原宿主队列；正文、历史与Writer不复制。
use super::*;
use serde::{Deserialize, Serialize};
#[cfg(test)]
mod tests;
/// 同一原Writer来源与其规范化后的期望代次；二者均来自原Input计数器。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorSavedTextCloseQualification {
    /// 文件请求捕获的原写代次，不能用后来相同正文替代来源。
    pub captured_content_generation: u64,
    /// 原Writer同栈规范化完成后的原写代次；最终关闭时必须仍未改变。
    pub expected_content_generation: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// 原宿主队列内的单次关闭意图；仅携身份，不缓存正文或复制作者。
pub struct EditorTextCloseRequest {
    /// 原文件路由；仍须同时匹配Input与Tab实例。
    pub path: String,
    /// 原作者Input身份，防止同路径重开继承旧决定。
    pub input: crate::ComponentId,
    /// 原已发布Tab的实例身份。
    pub tab: crate::ComponentId,
    /// 只由原未保存确认中的“放弃修改”签发。
    pub discard: bool,
    /// 同一原View静默事务的令牌；首次排队尚未签发。
    #[serde(default)]
    pub token: Option<u64>,
    /// 普通Tab为None；SaveClose只携原Writer来源，不复制正文或版本权威。
    #[serde(default)]
    pub saved: Option<EditorSavedTextCloseQualification>,
}
impl EditorTextCloseRequest {
    fn same_intent(&self, other: &Self) -> bool {
        self.path == other.path
            && self.input == other.input
            && self.tab == other.tab
            && self.discard == other.discard
            && self.saved == other.saved
    }
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn text_close_request(
        &self,
        path: &str,
        discard: bool,
    ) -> Option<EditorTextCloseRequest> {
        let input = self.text_document_surface_identity(path)?;
        let tab = self
            .all_panels()
            .into_iter()
            .find(|tab| tab.key == panel_key(path) && self.owns_published_text_tab(tab))?;
        Some(EditorTextCloseRequest {
            path: path.into(),
            input,
            tab: tab.instance_id(),
            discard,
            token: None,
            saved: None,
        })
    }
    /// 同时核原Input/Tab与Saved期望代次；正文相同不能替代本次Writer资格。
    pub fn matches_text_close_request(&self, request: &EditorTextCloseRequest) -> bool {
        self.owns_text_close_request(request)
            && request.saved.is_none_or(|saved| {
                self.text_document_content_generation(&request.path)
                    == Some(saved.expected_content_generation)
            })
    }
    /// 只辨原Input/Tab来源；资格过期仍须交同一owner取消，不得误路由成另一窗口。
    pub fn owns_text_close_request(&self, request: &EditorTextCloseRequest) -> bool {
        self.text_document_surface_identity(&request.path) == Some(request.input)
            && self.all_panels().iter().any(|tab| {
                tab.key == panel_key(&request.path)
                    && tab.instance_id() == request.tab
                    && self.owns_published_text_tab(tab)
            })
    }
    /// 相同原意图仍只存在原host_commands；重试不另建关闭队列。
    pub fn queue_text_close_request(&self, request: EditorTextCloseRequest) {
        if !self.matches_text_close_request(&request) {
            return;
        }
        self.with_state(|state| {
            let duplicate = state
                .host_commands
                .iter()
                .enumerate()
                .find_map(|(index, command)| {
                    if command.key != "text/close_source" {
                        return None;
                    }
                    let old = command.payload.as_deref().and_then(|payload| {
                        serde_json::from_str::<EditorTextCloseRequest>(payload).ok()
                    })?;
                    old.same_intent(&request)
                        .then_some((index, old.token.is_some()))
                });
            let command = EditorWorkbenchCommand::new("text/close_source")
                .with_payload(serde_json::to_string(&request).expect("纯关闭身份可序列化"));
            match duplicate {
                // 新手势可替换同意图的旧重试；原活跃View仍复用同token，不新增队列。
                Some((index, true)) if request.token.is_none() => {
                    state.host_commands[index] = command
                }
                Some(_) => {}
                None => state.host_commands.push(command),
            }
        });
    }
    /// 仅原宿主完成SourceQuiescence后调用；原dirty决定与最终移除仍在同一原owner。
    pub fn complete_text_close_request(&mut self, request: &EditorTextCloseRequest) -> bool {
        if !self.matches_text_close_request(request) {
            return false;
        }
        self.clear_text_close_notice(request);
        if request.discard || !self.unsaved_text_documents().contains(&request.path) {
            self.close_text_document(&request.path);
        } else {
            self.open_document_close_confirmation(panel_key(&request.path), &request.path);
        }
        true
    }
    /// 等待/拒绝通知不能调用会清embedded编辑与历史队列的publish_text_error。
    pub fn publish_text_close_notice(&self, request: &EditorTextCloseRequest, message: String) {
        if !self.owns_text_close_request(request) {
            return;
        }
        self.with_state(|state| {
            if let Some(document) = state.text_documents.get_mut(&request.path)
                && (document.error.is_none() || matches!(&document.error, Some(TextDocumentError::Lifecycle(_))))
                && !matches!(&document.error, Some(TextDocumentError::Lifecycle(old)) if old == &message)
            {
                document.error = Some(TextDocumentError::Lifecycle(message));
                document.revision = document.revision.wrapping_add(1);
            }
        });
    }
    /// 只清本生命周期诊断，不覆盖Writer/剪贴板原错误。
    pub fn clear_text_close_notice(&self, request: &EditorTextCloseRequest) {
        if !self.owns_text_close_request(request) {
            return;
        }
        self.with_state(|state| {
            if let Some(document) = state.text_documents.get_mut(&request.path)
                && matches!(&document.error, Some(TextDocumentError::Lifecycle(_)))
            {
                document.error = None;
                document.revision = document.revision.wrapping_add(1);
            }
        });
    }
}
