//! 原工作台意图与模态来源合同；真实Wry静默另由App原进程验收。
use super::*;
const PATH: &str = "notes.md";
fn owner(embedded: bool) -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new(1200., 800.);
    workbench.open_text_document(PATH, "原文".into());
    workbench.set_text_document_embedded(PATH, embedded);
    workbench.take_host_commands();
    workbench
}
fn requests(workbench: &EditorWorkbench) -> Vec<EditorTextCloseRequest> {
    workbench
        .take_host_commands()
        .into_iter()
        .filter(|command| command.key == "text/close_source")
        .map(|command| serde_json::from_str(command.payload.as_deref().unwrap()).unwrap())
        .collect()
}
#[test]
fn embedded_close_retries_one_original_intent_and_native_fallback_still_closes() {
    let mut workbench = owner(true);
    let original = workbench.text_close_request(PATH, false).unwrap();
    workbench.request_text_close(PATH);
    workbench.request_text_close(PATH);
    assert_eq!(requests(&workbench), vec![original.clone()]);
    assert!(workbench.matches_text_close_request(&original));
    let mut retried = original.clone();
    retried.token = Some(17);
    workbench.queue_text_close_request(retried);
    workbench.request_text_close(PATH);
    assert_eq!(requests(&workbench), vec![original]);
    let mut native = owner(false);
    native.request_text_close(PATH);
    assert!(native.text_document_surface_identity(PATH).is_none());
    assert!(requests(&native).is_empty());
}
#[test]
fn same_path_new_input_and_tab_cannot_consume_old_close() {
    let mut workbench = owner(true);
    let mut stale = workbench.text_close_request(PATH, true).unwrap();
    stale.token = Some(19);
    workbench.close_text_document(PATH);
    workbench.open_text_document(PATH, "新作者".into());
    workbench.set_text_document_embedded(PATH, true);
    let current = workbench.text_close_request(PATH, false).unwrap();
    assert_ne!(stale.input, current.input);
    assert_ne!(stale.tab, current.tab);
    workbench.queue_text_close_request(stale.clone());
    assert!(!workbench.complete_text_close_request(&stale));
    assert!(requests(&workbench).is_empty());
    assert_eq!(workbench.text_document_snapshot(PATH).unwrap().0, "新作者");
    assert!(workbench.matches_text_close_request(&current));
}
#[test]
fn dirty_cancel_discard_and_stale_modal_keep_original_identity() {
    for resolution in ["cancel", "discard", "save"] {
        let mut workbench = owner(true);
        workbench
            .edit_text_document_buffer(PATH, "原文", "草稿")
            .unwrap();
        let original = workbench.text_close_request(PATH, false).unwrap();
        workbench.open_document_close_confirmation(panel_key(PATH), PATH);
        if resolution == "save" {
            // 旧模态的决定不能继承给同key新作者；不启动任何Writer。
            workbench.close_text_document(PATH);
            workbench.open_text_document(PATH, "重开作者".into());
        }
        workbench.resolve_document_close(resolution);
        match resolution {
            "cancel" => {
                assert!(requests(&workbench).is_empty());
                assert!(workbench.matches_text_close_request(&original));
                assert_eq!(workbench.text_document_snapshot(PATH).unwrap().0, "草稿");
                assert!(workbench.text_document_history_state(PATH).0);
            }
            "discard" => {
                let commands = requests(&workbench);
                assert_eq!(commands.len(), 1);
                assert!(commands[0].discard);
                assert_eq!(
                    (commands[0].input, commands[0].tab),
                    (original.input, original.tab)
                );
                assert!(workbench.matches_text_close_request(&original));
                assert_eq!(workbench.text_document_snapshot(PATH).unwrap().0, "草稿");
            }
            _ => {
                assert!(workbench.take_host_commands().is_empty());
                assert_eq!(
                    workbench.text_document_snapshot(PATH).unwrap().0,
                    "重开作者"
                );
            }
        }
    }
}
#[test]
fn lifecycle_notice_keeps_original_edit_queue_history_and_host_error() {
    let mut workbench = owner(true);
    workbench
        .edit_text_document_buffer(PATH, "原文", "草稿")
        .unwrap();
    let original = workbench.text_close_request(PATH, false).unwrap();
    workbench.with_state(|state| {
        let document = state.text_documents.get_mut(PATH).unwrap();
        document.embedded_pending_history = true;
        document.embedded_edits.push(EmbeddedTextEdit {
            path: PATH.into(),
            identity: original.input,
            selection: 3,
            side: "modified".into(),
            command: "copy",
            text: None,
        });
    });
    let generation = workbench.text_document_content_generation(PATH);
    workbench.publish_text_close_notice(&original, "本次关闭取消".into());
    workbench.read_state(|state| {
        let document = &state.text_documents[PATH];
        assert!(document.embedded_pending_history);
        assert_eq!(document.embedded_edits.len(), 1);
    });
    assert_eq!(workbench.text_document_content_generation(PATH), generation);
    assert!(workbench.text_document_history_state(PATH).0);
    workbench.with_state(|state| {
        state.text_documents.get_mut(PATH).unwrap().error =
            Some(TextDocumentError::Host("原Writer错误".into()))
    });
    workbench.publish_text_close_notice(&original, "不能覆盖".into());
    workbench.clear_text_close_notice(&original);
    assert_eq!(
        workbench.text_document_surface_error(PATH).as_deref(),
        Some("原Writer错误")
    );
}

#[path = "tests/saved_qualification.rs"]
mod saved_qualification;
