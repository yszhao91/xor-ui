//! 只读匹配不得消费、复制或重排原命令。
use super::*;

#[test]
fn pending_command_predicate_keeps_original_order_payload_and_count() {
    let workbench = EditorWorkbench::new(1200., 800.);
    workbench.set_scene_documents(crate::EditorSceneDocumentModel {
        active_id: "current-doc".into(),
        ..Default::default()
    });
    let a = EditorWorkbenchCommand::new("first").with_payload("original");
    let b = EditorWorkbenchCommand::new("edit/cancel_context").with_payload("secondary");
    workbench.queue_host_command(a.clone());
    workbench.queue_host_command(b.clone());
    for _ in 0..2 {
        assert!(workbench.any_pending_host_command_for_document("current-doc", |c| c.key == b.key));
        assert!(
            !workbench.any_pending_host_command_for_document("current-doc", |c| c.key == "absent")
        );
        assert_eq!(workbench.pending_host_command_count(), 2);
    }
    assert!(!workbench.any_pending_host_command_for_document("foreign-doc", |_| true));
    assert_eq!(workbench.take_host_commands(), vec![a, b]);
    assert!(!workbench.any_pending_host_command_for_document("current-doc", |_| true));
}

#[test]
fn foreign_workspace_or_unavailable_source_never_matches_current_document() {
    let workbench = EditorWorkbench::new(1200., 800.);
    workbench.set_scene_documents(crate::EditorSceneDocumentModel {
        active_id: "current-doc".into(),
        ..Default::default()
    });
    workbench.queue_host_command(
        EditorWorkbenchCommand::new("cancel").with_workspace_scope(Some("foreign".into())),
    );
    workbench.queue_host_command(EditorWorkbenchCommand::new("cancel").with_workspace_scope(None));
    assert!(!workbench.any_pending_host_command_for_document("current-doc", |_| true));
    assert_eq!(workbench.take_host_commands().len(), 2);
}
