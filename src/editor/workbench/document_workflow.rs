//! 未保存关卡关闭确认与宿主命令映射。

use serde_json::json;

use super::*;

pub(super) enum PendingDocumentClose {
    Domain(String),
    Application(String),
    Text(text_documents::EditorTextCloseRequest),
}
impl EditorWorkbench {
    /// 应用退出复用原三选关闭Modal；token只绑定原Manager的本次关闭意图。
    pub fn open_application_close_confirmation(&mut self, token: String) {
        self.pending_workspace_close_id = None;
        self.pending_document_close_id = Some(PendingDocumentClose::Application(token));
        self.open_close_confirmation(
            &t("editor.application.label"),
            &t("editor.application.close_unsaved"),
        );
    }
    /// 宿主不能覆盖正在处理的文档/工作区关闭决定。
    pub fn is_close_confirmation_open(&self) -> bool {
        self.document_close_dialog.is_open()
    }
    /// 工作区关闭聚合所有关卡，复用原模态交互并提交独立的会话命令。
    pub fn open_workspace_close_confirmation(&mut self, session_id: String, title: &str) {
        self.open_close_confirmation(title, &t("editor.workspace.close_unsaved"));
        self.pending_document_close_id = None;
        self.pending_workspace_close_id = Some(session_id);
    }
    pub fn open_document_close_confirmation(
        &mut self,
        document_id: impl Into<String>,
        title: &str,
    ) {
        let document_id = document_id.into();
        self.pending_document_close_id =
            Some(if let Some(path) = document_id.strip_prefix("text:") {
                let Some(request) = self.text_close_request(path, false) else {
                    return;
                };
                PendingDocumentClose::Text(request)
            } else {
                PendingDocumentClose::Domain(document_id)
            });
        self.pending_workspace_close_id = None;
        self.open_close_confirmation(title, &t("editor.document.close_unsaved"));
    }

    fn open_close_confirmation(&mut self, title: &str, content: &str) {
        self.document_close_dialog = Modal::new(ModalConfig {
            title: format!("{} {title}", t("common.close")),
            content: content.to_string(),
            centered: true,
            closable: false,
            mask_closable: false,
            footer: Some(ModalFooter::Custom(vec![
                FooterButton {
                    text: t("editor.document.save_and_close"),
                    button_type: ButtonType::Primary,
                    loading: false,
                    disabled: false,
                },
                FooterButton {
                    text: t("editor.document.close_without_saving"),
                    button_type: ButtonType::Default,
                    loading: false,
                    disabled: false,
                },
                FooterButton {
                    text: t("common.cancel"),
                    button_type: ButtonType::Default,
                    loading: false,
                    disabled: false,
                },
            ])),
            ..ModalConfig::default()
        })
        .size(self.size.0, self.size.1);
        self.document_close_dialog
            .update_transform(&self.transform.world_transform);
        self.document_close_dialog.set_open(true);
    }

    pub(super) fn dispatch_document_close_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let propagation = Component::handle_event(&mut self.document_close_dialog, ctx, event);
        if self.consume_document_close_action(ctx) {
            EventPropagation::Stop
        } else {
            propagation
        }
    }
    /// 普通路由与捕获父回调消费同一动作；不向Modal二次派发指针事件。
    pub(in crate::editor::workbench) fn consume_document_close_action(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
    ) -> bool {
        let action = self.document_close_dialog.take_action();
        let resolution = match action {
            ModalAction::Custom(0) | ModalAction::Ok => Some("save"),
            ModalAction::Custom(1) => Some("discard"),
            ModalAction::Custom(2) | ModalAction::Cancel | ModalAction::Close => Some("cancel"),
            ModalAction::None | ModalAction::Custom(_) => None,
        };
        let Some(resolution) = resolution else {
            return false;
        };
        let capture = self.document_close_dialog.pointer_capture_registration();
        self.resolve_document_close(resolution);
        // 只归还本次已决定关闭的Modal能力，覆盖层清理由原组件生命周期完成。
        if let Some(capture) = capture {
            ctx.release_pointer(capture);
        }
        self.document_close_dialog.reconcile_runtime_state(ctx);
        ctx.request_redraw();
        true
    }
    /// 同一原模态决定的唯一消费点；文本决定须复核捕获的Input/Tab实例。
    pub(in crate::editor::workbench) fn resolve_document_close(&mut self, resolution: &str) {
        self.document_close_dialog.set_open(false);
        if let Some(session_id) = self.pending_workspace_close_id.take() {
            self.queue_host_command(
                EditorWorkbenchCommand::new("workspace/close_resolve").with_payload(
                    json!({"session_id": session_id, "resolution": resolution}).to_string(),
                ),
            );
        }
        if let Some(target) = self.pending_document_close_id.take() {
            match target {
                PendingDocumentClose::Text(mut request) => {
                    if self.matches_text_close_request(&request) {
                        match resolution {
                            "save" => self.queue_text_save(&request.path, true),
                            "discard" => {
                                request.discard = true;
                                let embedded = self.read_state(|s| {
                                    s.text_documents
                                        .get(&request.path)
                                        .is_some_and(|d| d.embedded)
                                });
                                if embedded {
                                    self.queue_text_close_request(request);
                                } else {
                                    self.complete_text_close_request(&request);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                PendingDocumentClose::Application(token) => {
                    self.queue_host_command(
                        EditorWorkbenchCommand::new("workspace/close_resolve").with_payload(
                            json!({"application_close_token": token, "resolution": resolution})
                                .to_string(),
                        ),
                    );
                }
                PendingDocumentClose::Domain(document_id) => {
                    self.dispatch_action(EditorAction::QueueHostCommand(
                        EditorWorkbenchCommand::new("document/close_resolve").with_payload(
                            json!({"document_id": document_id,"resolution": resolution})
                                .to_string(),
                        ),
                    ))
                }
            }
        }
    }
}
