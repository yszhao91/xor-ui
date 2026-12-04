//! 原文字目标失效或换到另一所有者，不得把一次菜单动作投递到新作者。
use super::*;

#[test]
fn readonly_chat_menu_cannot_turn_disabled_undo_into_domain_undo_after_hide_or_replace() {
    for replace in [false, true] {
        let mut runtime = chat();
        wb(&mut runtime).set_menu_item_states(vec![EditorMenuItemState {
            command: "edit/undo".into(),
            disabled: false,
            checked: false,
        }]);
        let original = runtime.focused();
        open(&mut runtime);
        assert!(disabled(&mut runtime, "undo"));
        if replace {
            wb(&mut runtime)
                .set_chat_editor_model("chat:one", model("reused-message-id", "新会话正文"));
        } else {
            wb(&mut runtime).open_text_document("other.md", "另一个作者".into());
        }
        render(&mut runtime);
        assert_no_effect(&mut runtime, "edit/undo");
        assert_ne!(runtime.focused(), original);
        assert!(disabled(&mut runtime, "undo"));
    }
}

#[test]
fn visible_other_input_and_chat_cannot_receive_old_menu_copy_and_return_cannot_revive_it() {
    for other_chat in [false, true] {
        let mut runtime = native();
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
        let original = runtime.focused().unwrap();
        let other = if other_chat {
            wb(&mut runtime).open_chat_editor("chat:two", model("two", "另一个会话正文"));
            let id = select_chat(&mut runtime, "chat:two");
            assert!(wb(&mut runtime).show_panel_raw("text:a.md"));
            render(&mut runtime);
            runtime.synchronize_native_focus(original, true);
            assert_eq!(runtime.focused(), Some(original));
            id
        } else {
            assert!(wb(&mut runtime).show_panel_raw("ai_assistant"));
            render(&mut runtime);
            wb(&mut runtime).with_state(|state| {
                state.ai_input.set_value("另一个输入框");
                state.ai_input.select_all();
            });
            wb(&mut runtime).read_state(|state| state.ai_input.id())
        };
        open(&mut runtime);
        if other_chat {
            assert!(wb(&mut runtime).show_panel_raw("chat:two"));
            render(&mut runtime);
        }
        runtime.synchronize_native_focus(other, true);
        assert_eq!(runtime.focused(), Some(other));
        assert_no_effect(&mut runtime, "edit/copy");
        if !other_chat {
            runtime.synchronize_native_focus(original, true);
            assert_eq!(runtime.focused(), Some(original));
            assert_no_effect(&mut runtime, "edit/copy");
            runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
            open(&mut runtime);
            assert_eq!(
                click_menu(&mut runtime, "edit/copy").clipboard_commands,
                vec![crate::ClipboardCommand::Write("原文档🧩".into())]
            );
        }
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}

#[test]
fn native_document_reopen_and_disabled_input_cannot_retarget_old_menu_undo() {
    for reopen in [false, true] {
        let mut runtime = native();
        runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("修改")));
        let changed = wb(&mut runtime).text_document_snapshot("a.md").unwrap().0;
        open(&mut runtime);
        assert!(!disabled(&mut runtime, "undo"));
        if reopen {
            wb(&mut runtime).close_text_document("a.md");
            wb(&mut runtime).open_text_document("a.md", "重开的新作者".into());
        } else {
            wb(&mut runtime).with_state(|state| {
                state
                    .text_documents
                    .get_mut("a.md")
                    .unwrap()
                    .input
                    .config
                    .disabled = true;
            });
        }
        render(&mut runtime);
        assert_no_effect(&mut runtime, "edit/undo");
        if reopen {
            assert_eq!(
                wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
                "重开的新作者"
            );
        } else {
            assert_eq!(
                wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
                changed
            );
        }
    }
}

#[test]
fn keyboard_menu_cannot_copy_a_new_chat_but_new_gesture_can_use_that_same_real_target() {
    let mut runtime = chat();
    let first = runtime.focused().unwrap();
    wb(&mut runtime).open_chat_editor("chat:two", model("two", "第二会话正文"));
    let second = select_chat(&mut runtime, "chat:two");
    assert_ne!(first, second);
    assert!(wb(&mut runtime).show_panel_raw("chat:one"));
    render(&mut runtime);
    runtime.synchronize_native_focus(first, true);
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::F10));
    assert!(wb(&mut runtime).visible_menu_open());
    // 原只读会话的第一个可用项是 Copy；期间仅通过宿主原入口改变会话与焦点。
    assert!(wb(&mut runtime).show_panel_raw("chat:two"));
    render(&mut runtime);
    runtime.synchronize_native_focus(second, true);
    let result = runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
    assert!(result.clipboard_commands.is_empty());
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    assert_eq!(runtime.focused(), Some(second));
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::F10));
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter))
            .clipboard_commands,
        vec![crate::ClipboardCommand::Write("第二会话正文".into())]
    );
}
