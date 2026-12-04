use super::*;
use crate::{TextEvent, UiRuntime};
#[test]
fn writer_normalization_keeps_one_undo_and_concurrent_draft() {
    let mut w = EditorWorkbench::new(1200., 800.);
    w.open_text_document("data/table.xtb", "original".into());
    w.edit_text_document_buffer("data/table.xtb", "original", "edited")
        .unwrap();
    w.reconcile_text_document_save("data/table.xtb", "edited", "canonical");
    w.publish_text_saved("data/table.xtb", "canonical");
    assert!(
        w.apply_text_document_history("data/table.xtb", "canonical", false)
            .unwrap()
    );
    assert_eq!(
        w.text_document_snapshot("data/table.xtb").unwrap().0,
        "original"
    );
    assert!(
        w.apply_text_document_history("data/table.xtb", "original", true)
            .unwrap()
    );
    assert_eq!(
        w.text_document_snapshot("data/table.xtb").unwrap().0,
        "canonical"
    );
    w.edit_text_document_buffer("data/table.xtb", "canonical", "concurrent")
        .unwrap();
    w.reconcile_text_document_save("data/table.xtb", "canonical", "saved-again");
    assert_eq!(
        w.text_document_snapshot("data/table.xtb").unwrap().0,
        "concurrent"
    );
}
#[test]
fn external_text_edit_waits_for_ime_and_reuses_native_history() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.open_text_document("notes.md", "原文".into());
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "text:notes.md")
        .unwrap()
        .1;
    let mut runtime = UiRuntime::new(workbench);
    let point = Point::new(rect.x + 40.0, rect.y + 70.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "ni".into(),
        Some(2),
    )));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(
        workbench
            .edit_text_document_buffer("notes.md", "原文", "wrong")
            .is_err()
    );
    assert_eq!(
        workbench.text_document_snapshot("notes.md").unwrap().0,
        "原文"
    );
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(String::new(), None)));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    workbench
        .edit_text_document_buffer("notes.md", "原文", "新文🧩")
        .unwrap();
    workbench
        .apply_text_document_history("notes.md", "新文🧩", false)
        .unwrap();
    assert_eq!(
        workbench.text_document_snapshot("notes.md").unwrap().0,
        "原文"
    );
}
#[test]
fn markdown_edits_save_payload_and_failed_save_preserve_buffer() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.open_text_document("Docs/说明.md", "# Title\n".into());
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(k, _)| k == "text:Docs/说明.md")
        .unwrap()
        .1;
    let mut runtime = UiRuntime::new(workbench);
    let point = Point::new(rect.x + 40.0, rect.y + 70.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("中文正文")));
    let mut key = KeyboardEvent::new(KeyCode::S, KeyboardEventType::Down);
    key.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let command = workbench
        .take_host_commands()
        .into_iter()
        .find(|c| c.key == "project/save_text")
        .expect("Ctrl+S应保存活动文本");
    let value: serde_json::Value =
        serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
    assert!(value["content"].as_str().unwrap().contains("中文正文"));
    assert_eq!(value["expected_content"], "# Title\n");
    workbench.publish_text_error("Docs/说明.md", "外部冲突".into());
    assert_eq!(workbench.unsaved_text_documents(), vec!["Docs/说明.md"]);
    let buffer = workbench.text_document_snapshot("Docs/说明.md").unwrap().0;
    workbench.open_text_document("Docs/说明.md", "外部文本".into());
    assert_eq!(
        workbench.text_document_snapshot("Docs/说明.md").unwrap().0,
        buffer
    );
    workbench.remap_text_documents("Docs", "Documentation");
    assert_eq!(
        workbench
            .text_document_snapshot("Documentation/说明.md")
            .unwrap()
            .0,
        buffer
    );
    assert!(workbench.text_document_snapshot("Docs/说明.md").is_none());
}
