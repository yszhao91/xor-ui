//! 实际 Runtime、原作者和菜单的边界回归；不是模拟另一个文件编辑器。
use super::*;
use crate::core::ClipboardEvent;
use crate::{ClipboardCommand, Theme, UiRuntime};

mod fixture;
mod palette;
mod regression;
use fixture::{render, runtime, select, wb};

#[test]
fn embedded_edits_keep_original_author_and_only_request_original_clipboard() {
    let mut r = runtime("a.md", false);
    assert!(select(
        &mut r,
        "a.md",
        1,
        "modified",
        vec![[1, 2, 1, 4]],
        true
    ));
    let copy = r.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    assert_eq!(
        copy.clipboard_commands,
        vec![ClipboardCommand::Write("文档".into())]
    );
    assert!(wb(&mut r).take_host_commands().is_empty());
    let paste = r.dispatch_event(&UiEvent::Edit(EditCommand::Paste));
    assert_eq!(paste.clipboard_commands, vec![ClipboardCommand::Read]);
    r.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("中文🧩".into())));
    let edits = wb(&mut r).take_embedded_text_edits();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].command, "paste");
    assert_eq!(edits[0].text.as_deref(), Some("中文🧩"));
    assert_eq!(edits[0].selection, 1);
    assert!(wb(&mut r).take_embedded_text_edits().is_empty());
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
    // 页面修改经原作者回执，不在排队时提前变更源文件或增加第二条历史。
    wb(&mut r)
        .edit_embedded_text_document("a.md", "新文档", "新中文🧩")
        .unwrap();
    assert!(!wb(&mut r).embedded_text_selection_matches("a.md", 1));
    assert!(
        r.dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands
            .is_empty()
    );
    select(&mut r, "a.md", 2, "modified", vec![], false);
    r.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(wb(&mut r).take_embedded_text_edits()[0].command, "undo");
    wb(&mut r)
        .embedded_text_document_history("a.md", "新中文🧩", false)
        .unwrap();
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
}

#[test]
fn readonly_original_side_and_ime_block_mutation_without_domain_fallback() {
    let mut r = runtime("git-working:a.md", true);
    select(
        &mut r,
        "git-working:a.md",
        4,
        "original",
        vec![[1, 1, 1, 4]],
        true,
    );
    let copy = r.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    assert_eq!(
        copy.clipboard_commands,
        vec![ClipboardCommand::Write("旧🧩".into())]
    );
    for command in [
        EditCommand::Cut,
        EditCommand::Paste,
        EditCommand::Delete,
        EditCommand::Undo,
        EditCommand::Redo,
    ] {
        let result = r.dispatch_event(&UiEvent::Edit(command));
        assert!(result.clipboard_commands.is_empty());
        assert!(wb(&mut r).take_embedded_text_edits().is_empty());
        assert!(wb(&mut r).take_host_commands().is_empty());
    }
    r.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    assert_eq!(wb(&mut r).take_embedded_text_edits()[0].side, "original");
    wb(&mut r).set_text_document_composing("git-working:a.md", true);
    assert!(
        r.dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands
            .is_empty()
    );
    assert!(wb(&mut r).take_embedded_text_edits().is_empty());
}

#[test]
fn oversized_utf8_selection_invalidates_prior_copy_without_old_text_leak() {
    let mut r = runtime("a.md", true);
    wb(&mut r).open_text_document_diff("a.md", "界".repeat(800_000), "新文档".into());
    wb(&mut r).set_text_document_embedded("a.md", true);
    select(&mut r, "a.md", 1, "original", vec![[1, 1, 1, 2]], false);
    assert!(select(
        &mut r,
        "a.md",
        2,
        "original",
        vec![[1, 1, 1, 800_001]],
        false
    ));
    assert!(wb(&mut r).embedded_text_selection_matches("a.md", 2));
    assert!(
        r.dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands
            .is_empty()
    );
    assert!(
        wb(&mut r)
            .text_document_surface_error("a.md")
            .unwrap()
            .contains("2MiB")
    );
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
}

#[test]
fn hidden_and_reopened_documents_cannot_take_focus_or_replay_queued_actions() {
    let mut r = runtime("a.md", false);
    let old = r.focused().unwrap();
    select(&mut r, "a.md", 1, "modified", vec![[1, 2, 1, 4]], true);
    r.dispatch_event(&UiEvent::Edit(EditCommand::Delete));
    wb(&mut r).open_text_document("b.md", "B".into());
    wb(&mut r).set_text_document_embedded("b.md", true);
    render(&mut r);
    assert!(!select(
        &mut r,
        "a.md",
        2,
        "modified",
        vec![[1, 1, 1, 2]],
        true
    ));
    assert!(wb(&mut r).take_embedded_text_edits().is_empty());
    r.synchronize_native_focus(old, true);
    assert_ne!(r.focused(), Some(old));
    let b = wb(&mut r).text_document_surface_identity("b.md").unwrap();
    r.synchronize_native_focus(b, true);
    r.synchronize_native_focus(old, false);
    assert_eq!(r.focused(), Some(b));
    wb(&mut r).close_text_document("a.md");
    wb(&mut r).open_text_document("a.md", "重新打开".into());
    render(&mut r);
    r.synchronize_native_focus(old, true);
    assert_ne!(r.focused(), Some(old));
    let a = wb(&mut r).text_document_surface_identity("a.md").unwrap();
    r.synchronize_native_focus(a, true);
    assert_eq!(r.focused(), Some(a));
}

#[test]
fn original_input_focus_is_released_by_target_even_after_its_tab_is_hidden() {
    let mut r = runtime("a.md", false);
    let a = r.focused().unwrap();
    wb(&mut r).set_text_document_embedded("a.md", false);
    r.dispatch_event(&UiEvent::Text(crate::TextEvent::new("A")));
    let expected = wb(&mut r).text_document_snapshot("a.md").unwrap().0;
    assert!(expected.contains('A'));
    wb(&mut r).open_text_document("b.md", "B".into());
    render(&mut r);
    let b = wb(&mut r).text_document_surface_identity("b.md").unwrap();
    r.synchronize_native_focus(b, true);
    // 原 A 仍在作者目录，不能因为它已隐藏就丢失 Blur。
    wb(&mut r).with_state(|s| {
        let document = s.text_documents.get_mut("a.md").unwrap();
        document.input.handle_event(
            &mut crate::EventCtx::default(),
            &UiEvent::Text(crate::TextEvent::new("幽灵输入")),
        );
    });
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        expected
    );
    r.synchronize_native_focus(a, false);
    assert_eq!(r.focused(), Some(b));
    let mut palette = crate::KeyboardEvent::new(crate::KeyCode::P, crate::KeyboardEventType::Down);
    palette.ctrl = true;
    palette.shift = true;
    r.dispatch_event(&UiEvent::Keyboard(palette));
    assert!(wb(&mut r).command_palette.is_open());
    wb(&mut r).with_state(|s| {
        s.text_documents
            .get_mut("b.md")
            .unwrap()
            .input
            .handle_event(
                &mut crate::EventCtx::default(),
                &UiEvent::Text(crate::TextEvent::new("弹层不应留下焦点")),
            );
    });
    assert_eq!(wb(&mut r).text_document_snapshot("b.md").unwrap().0, "B");
}

#[test]
fn webview_readiness_cannot_hide_original_input_during_native_ime_composition() {
    let mut r = runtime("a.md", false);
    wb(&mut r).set_text_document_embedded("a.md", false);
    r.dispatch_event(&UiEvent::Ime(crate::core::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    assert!(wb(&mut r).text_document_native_composing("a.md"));
    wb(&mut r).set_text_document_embedded("a.md", true);
    assert!(wb(&mut r).text_document_native_composing("a.md"));
    r.dispatch_event(&UiEvent::Ime(crate::core::ImeEvent::Commit("拼".into())));
    assert!(!wb(&mut r).text_document_native_composing("a.md"));
    assert!(
        wb(&mut r)
            .text_document_snapshot("a.md")
            .unwrap()
            .0
            .contains('拼')
    );
    wb(&mut r).set_text_document_embedded("a.md", true);
    assert!(wb(&mut r).read_state(|s| s.text_documents["a.md"].embedded));
}

mod window_ownership;
