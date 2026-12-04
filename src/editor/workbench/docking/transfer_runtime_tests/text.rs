//! 源取消/成功移交后均继续使用原Input修订、历史和真实Edit剪贴板出口。
use super::*;
const PATH: &str = "Docs/transfer.md";
const KEY: &str = "text:Docs/transfer.md";
fn original(runtime: &mut UiRuntime) -> (crate::ComponentId, String, u64, bool, bool) {
    wb(runtime).read_state(|s| {
        let d = &s.text_documents[PATH];
        (
            d.input.id(),
            d.input.value().into(),
            d.revision,
            d.input.can_undo_text(),
            d.input.can_redo_text(),
        )
    })
}
fn open(runtime: &mut UiRuntime) {
    wb(runtime).open_text_document(PATH, "原文".into());
    wb(runtime)
        .edit_text_document_buffer(PATH, "原文", "改文🧩")
        .unwrap();
    focus(runtime);
}
fn focus(runtime: &mut UiRuntime) {
    assert!(wb(runtime).show_panel_raw(KEY));
    render(runtime);
    let rect = wb(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == KEY)
        .unwrap()
        .1;
    click(runtime, Rect::new(rect.x + 30., rect.y + 60., 4., 4.));
    assert_eq!(runtime.focused(), Some(original(runtime).0));
}
#[test]
fn dock_transfer_pending_native_failure_keeps_original_text_author_and_native_ime() {
    let mut source = fixture();
    open(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let before = original(&mut source);
    let tree = serde_json::to_value(wb(&mut source).dock_layout_snapshot()).unwrap();
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    assert_eq!(original(&mut source), before);
    assert!(wb(&mut source).read_state(|s| s.text_documents[PATH].input.has_ime_preedit()));
    assert_eq!(
        serde_json::to_value(wb(&mut source).dock_layout_snapshot()).unwrap(),
        tree
    );
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(String::new(), None)));
    source.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(original(&mut source).1, "原文");
    source.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    assert_eq!(
        source
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write("原文".into())]
    );
    assert_eq!(original(&mut source).0, before.0);
}
#[test]
fn dock_transfer_success_publishes_once_and_destination_undo_uses_original_history() {
    let mut source = fixture();
    open(&mut source);
    let before = original(&mut source);
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    assert!(wb(&mut source).can_commit_detach_request(&request));
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    assert_eq!(source.focused(), None);
    wb(&mut destination).activate_detached_host();
    focus(&mut destination);
    assert_eq!(original(&mut destination), before);
    destination.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(original(&mut destination).1, "原文");
    // 旧源随后同步不能再次给已移交Input派发迟到Blur。
    source.synchronize();
    assert_eq!(destination.focused(), Some(before.0));
    destination.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    assert_eq!(
        destination
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write("原文".into())]
    );
    assert_eq!(original(&mut source).0, before.0);
    assert!(!wb(&mut source).dock_layout.contains_tab_key(KEY));
}
