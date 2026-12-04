//! 位置投影不能读到外部修订后的正文，历史意图只能单次进入原作者。
use super::*;

#[test]
fn foreign_author_revision_invalidates_projected_ranges_and_pending_history_is_single_use() {
    let mut r = runtime("a.md", false);
    let revision = wb(&mut r).text_document_revision("a.md").unwrap();
    assert!(select(
        &mut r,
        "a.md",
        1,
        "modified",
        vec![[1, 1, 1, 4]],
        true
    ));
    wb(&mut r)
        .edit_embedded_text_document("a.md", "新文档", "外部修订")
        .unwrap();
    assert!(
        r.dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands
            .is_empty()
    );
    assert!(!wb(&mut r).set_embedded_text_selection(
        "a.md",
        EmbeddedTextSelection {
            token: 2,
            side: "modified".into(),
            ranges: vec![[1, 1, 1, 4]],
            revision,
            eol: "\n".into(),
            line_copy: false,
            delete: true,
        }
    ));
    assert!(select(&mut r, "a.md", 3, "modified", vec![], true));
    r.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    r.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(wb(&mut r).take_embedded_text_edits().len(), 1);
    wb(&mut r)
        .embedded_text_document_history("a.md", "外部修订", false)
        .unwrap();
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
    assert!(select(&mut r, "a.md", 4, "modified", vec![], true));
    assert_eq!(
        wb(&mut r).text_document_history_state("a.md"),
        (false, true)
    );
    r.dispatch_event(&UiEvent::Edit(EditCommand::Redo));
    assert_eq!(wb(&mut r).take_embedded_text_edits()[0].command, "redo");
}

#[test]
fn empty_selection_copy_reads_original_line_and_success_does_not_hide_unrelated_host_errors() {
    let mut r = runtime("a.md", false);
    wb(&mut r).publish_text_error("a.md", "原文件保存冲突".into());
    let revision = wb(&mut r).text_document_revision("a.md").unwrap();
    assert!(wb(&mut r).set_embedded_text_selection(
        "a.md",
        EmbeddedTextSelection {
            token: 1,
            side: "modified".into(),
            ranges: vec![[1, 1, 1, 4]],
            revision,
            eol: "\r\n".into(),
            line_copy: true,
            delete: true,
        }
    ));
    assert_eq!(
        r.dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write("新文档\r\n".into())]
    );
    assert_eq!(
        wb(&mut r).text_document_surface_error("a.md").as_deref(),
        Some("原文件保存冲突")
    );
}
