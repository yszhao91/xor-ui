//! 原 Runtime/菜单/文字作者的来源资格验收；正常控件与领域行为分别保持。
use super::*;
use crate::core::EditCommand;
#[path = "tests/files.rs"]
mod files;
#[path = "tests/files_qualification.rs"]
mod files_qualification;
#[path = "tests/fixture.rs"]
mod fixture;
#[path = "tests/replacement.rs"]
mod replacement;
use fixture::*;

#[test]
fn normal_top_menu_copy_and_undo_keep_original_native_author_and_history() {
    let mut runtime = native();
    let id = runtime.focused();
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    open(&mut runtime);
    assert_eq!(
        click_menu(&mut runtime, "edit/copy").clipboard_commands,
        vec![crate::ClipboardCommand::Write("原文档🧩".into())]
    );
    assert_eq!(runtime.focused(), id);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("改后文本")));
    open(&mut runtime);
    click_menu(&mut runtime, "edit/undo");
    assert_eq!(
        wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
        "原文档🧩"
    );
    assert_eq!(runtime.focused(), id);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn top_menu_cancel_or_activation_never_leaves_a_guard_on_palette_or_shortcuts() {
    let mut runtime = native();
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    assert!(!wb(&mut runtime).visible_menu_open());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("改后文本")));
    let mut undo = crate::KeyboardEvent::new(crate::KeyCode::Z, crate::KeyboardEventType::Down);
    undo.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(undo));
    assert_eq!(
        wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
        "原文档🧩"
    );
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    open(&mut runtime);
    click_menu(&mut runtime, "edit/copy");
    let mut key = crate::KeyboardEvent::new(crate::KeyCode::P, crate::KeyboardEventType::Down);
    key.ctrl = true;
    key.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
    assert!(wb(&mut runtime).command_palette.is_open());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("edit/copy")));
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter))
            .clipboard_commands,
        vec![crate::ClipboardCommand::Write("原文档🧩".into())]
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn domain_menu_without_text_source_keeps_original_host_copy_and_undo() {
    let mut runtime = root(profile());
    wb(&mut runtime).set_menu_item_states(vec![
        EditorMenuItemState {
            command: "edit/copy".into(),
            disabled: false,
            checked: false,
        },
        EditorMenuItemState {
            command: "edit/undo".into(),
            disabled: false,
            checked: false,
        },
    ]);
    for command in ["edit/copy", "edit/undo"] {
        open(&mut runtime);
        assert!(
            click_menu(&mut runtime, command)
                .clipboard_commands
                .is_empty()
        );
        let commands = wb(&mut runtime).take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, command);
    }
}
