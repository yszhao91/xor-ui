//! 复用原真实模态/FocusManager夹具，校验来源只穿过一次原递归。
use super::*;

fn fixture(runtime: &mut UiRuntime) -> &mut Root {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn closed_modal_origin_is_exact_and_never_leaks_to_later_edits() {
    assert_eq!(EventCtx::default().deferred_edit_origin(), None);
    let root = Root::new(Change::None);
    let input = root.input.id();
    let overlay = root.palette.overlay_id();
    let mut runtime = UiRuntime::new(root);
    runtime.synchronize_native_focus(input, true);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::P));
    let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(runtime.focused(), Some(input));
    assert_eq!(
        result.clipboard_commands,
        vec![ClipboardCommand::Write("原作者🧩".into())]
    );
    assert_eq!(fixture(&mut runtime).edit_origins, vec![Some(overlay)]);
    assert!(runtime.synchronize().clipboard_commands.is_empty());
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    assert_eq!(
        fixture(&mut runtime).edit_origins,
        vec![Some(overlay), None]
    );
}

#[test]
fn invalid_original_modal_or_restored_author_never_exposes_an_origin() {
    for change in [
        Change::Redirect,
        Change::Disable,
        Change::Replace,
        Change::Modal,
        Change::KeepOpen,
    ] {
        let root = Root::new(change);
        let input = root.input.id();
        let mut runtime = UiRuntime::new(root);
        runtime.synchronize_native_focus(input, true);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::P));
        let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        assert!(result.clipboard_commands.is_empty());
        assert!(fixture(&mut runtime).edit_origins.is_empty());
    }
}

#[test]
fn original_unfocused_domain_restoration_keeps_the_same_modal_receipt() {
    let root = Root::new(Change::None);
    let overlay = root.palette.overlay_id();
    let mut runtime = UiRuntime::new(root);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::P));
    let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(result.clipboard_commands.is_empty());
    assert_eq!(runtime.focused(), None);
    assert_eq!(fixture(&mut runtime).fallback_edits, 1);
    assert_eq!(fixture(&mut runtime).edit_origins, vec![Some(overlay)]);
}
