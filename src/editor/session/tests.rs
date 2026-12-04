//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

fn empty_document(entity_id: &str) -> InspectorDocument {
    InspectorDocument::new(vec![entity_id.to_string()], Vec::new())
}

#[test]
fn identical_authoritative_snapshot_is_a_no_op() {
    let document = empty_document("entity-a");
    let mut session = InspectorSession::new(document.clone());

    assert!(!session.synchronize_selection(vec![document]));
}

#[test]
fn changed_authoritative_snapshot_requests_rebuild() {
    let mut session = InspectorSession::new(empty_document("entity-a"));

    assert!(session.synchronize_selection(vec![empty_document("entity-b")]));
    assert_eq!(
        session.document().selected_entity_ids,
        vec!["entity-b".to_string()]
    );
}
