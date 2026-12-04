//! 真实Runtime/Input正文与界面事件修订合同，沿原FocusManager/历史/IME。
use super::*;
use crate::core::ClipboardEvent;
use crate::{ClipboardCommand, EditCommand, ImeEvent, TextEvent, Theme, UiRuntime};
const PATH: &str = "Docs/revision.md";
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}
fn fixture() -> UiRuntime {
    let mut root = EditorWorkbench::new(1440.0, 900.0);
    root.open_text_document(PATH, "原文🧩".into());
    let mut runtime = UiRuntime::new(root);
    render(&mut runtime);
    focus(&mut runtime);
    runtime
}
fn focus(runtime: &mut UiRuntime) {
    let rect = wb(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "text:Docs/revision.md")
        .unwrap()
        .1;
    let point = Point::new(rect.x + 40.0, rect.y + 70.0);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    assert_eq!(
        runtime.focused(),
        wb(runtime).text_document_surface_identity(PATH)
    );
}
fn revision(runtime: &mut UiRuntime) -> u64 {
    wb(runtime).text_document_revision(PATH).unwrap()
}
fn value(runtime: &mut UiRuntime) -> String {
    wb(runtime).text_document_snapshot(PATH).unwrap().0
}
#[test]
fn actual_native_focus_selection_copy_and_blur_preserve_original_document_revision() {
    let mut runtime = fixture();
    let before = revision(&mut runtime);
    let identity = wb(&mut runtime).text_document_surface_identity(PATH);
    let history = wb(&mut runtime).text_document_history_state(PATH);
    focus(&mut runtime);
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    let copy = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    assert_eq!(
        copy.clipboard_commands,
        vec![ClipboardCommand::Write("原文🧩".into())]
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Left));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(revision(&mut runtime), before);
    assert_eq!(
        wb(&mut runtime).text_document_surface_identity(PATH),
        identity
    );
    assert_eq!(wb(&mut runtime).text_document_history_state(PATH), history);
    assert_eq!(value(&mut runtime), "原文🧩");
    assert_eq!(runtime.focused(), None);
}
#[test]
fn actual_native_text_undo_redo_and_ime_commit_advance_only_on_real_writes() {
    let mut runtime = fixture();
    let identity = wb(&mut runtime).text_document_surface_identity(PATH);
    let mut current = revision(&mut runtime);
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    assert_eq!(revision(&mut runtime), current);
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("新文🧩")));
    current = current.wrapping_add(1);
    assert_eq!(revision(&mut runtime), current);
    assert_eq!(value(&mut runtime), "新文🧩");
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    current = current.wrapping_add(1);
    assert_eq!(revision(&mut runtime), current);
    assert_eq!(value(&mut runtime), "原文🧩");
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Redo));
    current = current.wrapping_add(1);
    assert_eq!(revision(&mut runtime), current);
    assert_eq!(value(&mut runtime), "新文🧩");
    for event in [ImeEvent::Enabled, ImeEvent::Preedit("ni".into(), Some(2))] {
        runtime.dispatch_event(&UiEvent::Ime(event));
    }
    assert_eq!(revision(&mut runtime), current);
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Commit("你".into())));
    current = current.wrapping_add(1);
    assert_eq!(revision(&mut runtime), current);
    assert_eq!(value(&mut runtime), "新文🧩你");
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("粘".into())));
    current = current.wrapping_add(1);
    assert_eq!(revision(&mut runtime), current);
    assert_eq!(value(&mut runtime), "新文🧩你粘");
    assert_eq!(
        wb(&mut runtime).text_document_surface_identity(PATH),
        identity
    );
}
#[test]
fn actual_native_noop_text_history_and_ime_preedit_cancellation_keep_revision() {
    let mut runtime = fixture();
    let before = revision(&mut runtime);
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("")));
    for event in [
        ImeEvent::Enabled,
        ImeEvent::Preedit("pin".into(), Some(3)),
        ImeEvent::Preedit(String::new(), None),
        ImeEvent::Disabled,
    ] {
        runtime.dispatch_event(&UiEvent::Ime(event));
    }
    assert_eq!(revision(&mut runtime), before);
    assert_eq!(value(&mut runtime), "原文🧩");
    assert_eq!(
        wb(&mut runtime).text_document_history_state(PATH),
        (false, false)
    );
}
#[test]
fn explicit_save_diagnostic_and_markdown_presentation_keep_original_surface_revision_semantics() {
    let mut root = EditorWorkbench::new(1440.0, 900.0);
    root.open_text_document(PATH, "原文".into());
    let initial = root.text_document_revision(PATH).unwrap();
    assert!(root.set_text_document_presentation(PATH, "split"));
    let presentation = root.text_document_revision(PATH).unwrap();
    assert_ne!(presentation, initial);
    root.publish_text_saved(PATH, "原文");
    let saved = root.text_document_revision(PATH).unwrap();
    assert_ne!(saved, presentation);
    root.publish_text_error(PATH, "保存冲突".into());
    assert_ne!(root.text_document_revision(PATH).unwrap(), saved);
}
