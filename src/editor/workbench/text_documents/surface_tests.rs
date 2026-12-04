use super::*;
#[test]
fn embedded_large_buffer_keeps_wire_limit_history_and_save_baseline() {
    let mut w = EditorWorkbench::new(1200.0, 800.0);
    let original = "文".repeat(30000);
    w.open_text_document("large.md", original.clone());
    assert!(w.read_text_document_buffer("large.md").is_err());
    let edited = format!("{original}🧩");
    assert!(
        w.edit_embedded_text_document("large.md", &original, &edited)
            .unwrap()
    );
    assert!(
        w.embedded_text_document_history("large.md", &edited, false)
            .unwrap()
    );
    assert_eq!(
        w.text_document_snapshot("large.md").unwrap(),
        (original.clone(), original.clone())
    );
    w.edit_embedded_text_document("large.md", &original, &edited)
        .unwrap();
    w.embedded_text_document_action("large.md", "save");
    let commands = w.take_host_commands();
    assert_eq!(commands.len(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_ref().unwrap()).unwrap();
    assert_eq!(payload["content"], edited);
    assert_eq!(payload["expected_content"], original);
}
#[test]
fn embedded_ime_close_and_readonly_git_diff_are_guarded() {
    let mut w = EditorWorkbench::new(1200.0, 800.0);
    w.open_text_document("notes.md", "中文".into());
    w.set_text_document_composing("notes.md", true);
    w.embedded_text_document_action("notes.md", "close");
    assert!(w.text_document_snapshot("notes.md").is_some());
    w.set_text_document_composing("notes.md", false);
    w.embedded_text_document_action("notes.md", "close");
    assert!(w.text_document_snapshot("notes.md").is_none());
    w.open_text_document_diff("git-working:notes.md", "旧".into(), "新".into());
    assert!(
        w.edit_embedded_text_document("git-working:notes.md", "新", "损坏")
            .is_err()
    );
    w.embedded_text_document_action("git-working:notes.md", "save");
    assert!(w.take_host_commands().is_empty());
}
#[test]
fn text_context_contributes_same_commands_and_restores_without_text_surface() {
    let mut w = EditorWorkbench::new(1200.0, 800.0);
    w.open_text_document("a.md", "# A".into());
    w.layout();
    assert_eq!(w.active_text_document_path().as_deref(), Some("a.md"));
    let contribution = Some((
        "Markdown".into(),
        vec![crate::CommandPaletteItem::new("text/preview", "预览").group("预览")],
    ));
    assert!(w.set_document_tool_contribution(contribution.clone()));
    assert!(!w.set_document_tool_contribution(contribution));
    w.close_text_document("a.md");
    assert_eq!(w.active_text_document_path(), None);
    assert!(w.set_document_tool_contribution(None));
}

#[test]
fn closing_and_reopening_same_path_changes_author_identity() {
    let mut w = EditorWorkbench::new(1200.0, 800.0);
    w.open_text_document("same.md", "old".into());
    let id = w.text_document_surface_identity("same.md");
    w.close_text_document("same.md");
    w.open_text_document("same.md", "new".into());
    assert_ne!(id, w.text_document_surface_identity("same.md"));
}
