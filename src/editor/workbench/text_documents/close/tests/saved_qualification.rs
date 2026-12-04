//! 仅原UI作者/队列资格合同；不把此层complete调用称为真实Wry静默验收。
use super::*;
fn saved_request(workbench: &EditorWorkbench, captured: u64) -> EditorTextCloseRequest {
    let mut request = workbench.text_close_request(PATH, false).unwrap();
    request.saved = Some(EditorSavedTextCloseQualification {
        captured_content_generation: captured,
        expected_content_generation: workbench.text_document_content_generation(PATH).unwrap(),
    });
    request
}
#[test]
fn saved_and_fresh_tab_intents_keep_distinct_original_qualification_in_one_queue() {
    let mut workbench = owner(true);
    workbench
        .edit_text_document_buffer(PATH, "原文", "requested")
        .unwrap();
    let captured = workbench.text_document_content_generation(PATH).unwrap();
    workbench.reconcile_text_document_save(PATH, "requested", "canonical");
    workbench.publish_text_saved(PATH, "canonical");
    let normal = workbench.text_close_request(PATH, false).unwrap();
    let generation = workbench.text_document_content_generation(PATH).unwrap();
    let mut saved = saved_request(&workbench, captured);
    saved.token = Some(31);
    workbench.queue_text_close_request(saved.clone());
    workbench.queue_text_close_request(normal.clone());
    assert_eq!(requests(&workbench), vec![saved.clone(), normal.clone()]);
    // 不同Writer原捕获来源不能共享token或替换普通手势。
    let mut other = saved.clone();
    other.saved.as_mut().unwrap().captured_content_generation = generation;
    workbench.queue_text_close_request(saved.clone());
    workbench.queue_text_close_request(other.clone());
    assert_eq!(requests(&workbench), vec![saved, other]);
    assert!(workbench.matches_text_close_request(&normal));
}
#[test]
fn saved_close_rejects_edit_then_undo_to_identical_saved_bytes_without_losing_author() {
    let mut workbench = owner(true);
    workbench
        .edit_text_document_buffer(PATH, "原文", "已保存草稿")
        .unwrap();
    workbench.publish_text_saved(PATH, "已保存草稿");
    let generation = workbench.text_document_content_generation(PATH).unwrap();
    let saved = saved_request(&workbench, generation);
    workbench
        .edit_text_document_buffer(PATH, "已保存草稿", "后来输入")
        .unwrap();
    assert!(
        workbench
            .apply_text_document_history(PATH, "后来输入", false)
            .unwrap()
    );
    assert_eq!(
        workbench.text_document_snapshot(PATH).unwrap(),
        ("已保存草稿".into(), "已保存草稿".into())
    );
    assert_ne!(
        workbench.text_document_content_generation(PATH),
        Some(generation)
    );
    let history = workbench.text_document_history_state(PATH);
    assert!(!workbench.matches_text_close_request(&saved));
    workbench.queue_text_close_request(saved.clone());
    assert!(requests(&workbench).is_empty());
    assert!(!workbench.complete_text_close_request(&saved));
    assert_eq!(
        workbench.text_document_surface_identity(PATH),
        Some(saved.input)
    );
    assert_eq!(workbench.text_document_history_state(PATH), history);
    let normal = workbench.text_close_request(PATH, false).unwrap();
    assert!(
        workbench.matches_text_close_request(&normal),
        "后来明确手势仍可独立关闭"
    );
}
#[test]
fn own_writer_normalization_keeps_captured_and_expected_original_generations() {
    let mut workbench = owner(false);
    workbench
        .edit_text_document_buffer(PATH, "原文", "requested")
        .unwrap();
    let captured = workbench.text_document_content_generation(PATH).unwrap();
    workbench.reconcile_text_document_save(PATH, "requested", "canonical");
    workbench.publish_text_saved(PATH, "canonical");
    let request = saved_request(&workbench, captured);
    let qualification = request.saved.unwrap();
    assert_eq!(qualification.captured_content_generation, captured);
    assert_ne!(
        qualification.expected_content_generation, captured,
        "规范化也改变同一个原Input代次"
    );
    assert_eq!(
        workbench.text_document_snapshot(PATH).unwrap(),
        ("canonical".into(), "canonical".into())
    );
    assert!(workbench.set_text_document_presentation(PATH, "split"));
    let decoded: EditorTextCloseRequest =
        serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(decoded, request);
    assert!(workbench.matches_text_close_request(&request));
    assert!(
        workbench.complete_text_close_request(&request),
        "无JS原生回退保合法规范化关闭"
    );
    assert_eq!(workbench.text_document_surface_identity(PATH), None);
}
#[test]
fn stale_saved_qualification_cannot_enter_same_key_reopened_author() {
    let mut workbench = owner(true);
    let generation = workbench.text_document_content_generation(PATH).unwrap();
    let old = saved_request(&workbench, generation);
    workbench.close_text_document(PATH);
    workbench.open_text_document(PATH, "重新打开".into());
    workbench.set_text_document_embedded(PATH, true);
    let new = workbench.text_close_request(PATH, false).unwrap();
    assert_ne!((old.input, old.tab), (new.input, new.tab));
    workbench.queue_text_close_request(old.clone());
    assert!(requests(&workbench).is_empty());
    assert!(!workbench.complete_text_close_request(&old));
    assert!(workbench.matches_text_close_request(&new));
    assert_eq!(
        workbench.text_document_snapshot(PATH).unwrap().0,
        "重新打开"
    );
}
