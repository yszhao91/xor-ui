//! 真实 Runtime 输入路径的编辑合同，不以手工修改内部模型代替事件执行。

use super::*;
use crate::core::{ClipboardCommand, TextEvent, UiRuntime};

fn input(runtime: &mut UiRuntime) -> &mut Input {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn runtime(config: InputConfig) -> UiRuntime {
    let mut runtime = UiRuntime::new(Input::new(config).size(300.0, 80.0));
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime
}

fn key(key: KeyCode, ctrl: bool, shift: bool) -> UiEvent {
    UiEvent::Keyboard(KeyboardEvent {
        key,
        ctrl,
        shift,
        alt: false,
        meta: false,
        repeat: false,
        event_type: KeyboardEventType::Down,
    })
}

fn text(runtime: &mut UiRuntime, text: &str) {
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new(text)));
}

#[test]
fn typing_is_grouped_and_undo_redo_stay_in_focused_input() {
    let mut runtime = runtime(InputConfig::new());
    for grapheme in ["你", "e\u{301}", "👩‍💻"] {
        text(&mut runtime, grapheme);
    }
    assert_eq!(input(&mut runtime).caret_grapheme_index(), 3);
    assert!(
        runtime
            .dispatch_event(&key(KeyCode::Z, true, false))
            .consumed
    );
    assert_eq!(input(&mut runtime).value(), "");
    assert!(
        runtime
            .dispatch_event(&key(KeyCode::Y, true, false))
            .consumed
    );
    assert_eq!(input(&mut runtime).value(), "你e\u{301}👩‍💻");
    runtime.dispatch_event(&key(KeyCode::Z, true, false));
    runtime.dispatch_event(&key(KeyCode::Z, true, true));
    assert_eq!(input(&mut runtime).caret_grapheme_index(), 3);
}

#[test]
fn ime_commit_and_paste_are_separate_atomic_edits_with_selection_restore() {
    let mut runtime = runtime(InputConfig::new().value("原始文字"));
    runtime.dispatch_event(&key(KeyCode::A, true, false));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("zhong".into(), Some(5))));
    assert_eq!(input(&mut runtime).value(), "原始文字");
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Commit("中文👩‍💻".into())));
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("/材质".into())));
    runtime.dispatch_event(&key(KeyCode::Z, true, false));
    assert_eq!(input(&mut runtime).value(), "中文👩‍💻");
    runtime.dispatch_event(&key(KeyCode::Z, true, false));
    assert_eq!(input(&mut runtime).value(), "原始文字");
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("原始文字")
    );
    assert_eq!(input(&mut runtime).caret_grapheme_index(), 4);
}

#[test]
fn new_edit_after_undo_invalidates_redo_and_binding_change_retires_history() {
    let mut runtime = runtime(InputConfig::new().value("旧对象"));
    text(&mut runtime, "/a");
    runtime.dispatch_event(&key(KeyCode::Z, true, false));
    text(&mut runtime, "/b");
    assert!(!input(&mut runtime).redo_text());
    assert_eq!(input(&mut runtime).value(), "旧对象/b");
    input(&mut runtime).set_value("新对象");
    assert!(!input(&mut runtime).undo_text());
    assert_eq!(input(&mut runtime).value(), "新对象");
}

#[test]
fn unicode_word_navigation_selection_and_deletion_keep_graphemes_intact() {
    let mut runtime = runtime(InputConfig::new().value("alpha e\u{301}👩‍💻"));
    runtime.dispatch_event(&key(KeyCode::Left, true, true));
    assert_eq!(input(&mut runtime).selected_text().as_deref(), Some("👩‍💻"));
    runtime.dispatch_event(&key(KeyCode::Backspace, false, false));
    assert_eq!(input(&mut runtime).value(), "alpha e\u{301}");
    runtime.dispatch_event(&key(KeyCode::Backspace, true, false));
    assert_eq!(input(&mut runtime).value(), "alpha ");
    runtime.dispatch_event(&key(KeyCode::Z, true, false));
    // 选区删除和紧随的词删除不能合并，恢复词但不恢复前一个 emoji 删除。
    assert_eq!(input(&mut runtime).value(), "alpha e\u{301}");
    runtime.dispatch_event(&key(KeyCode::Home, false, false));
    runtime.dispatch_event(&key(KeyCode::Delete, true, false));
    assert_eq!(input(&mut runtime).value(), " e\u{301}");
}

#[test]
fn plain_arrows_collapse_selection_without_skipping_adjacent_grapheme() {
    let mut runtime = runtime(InputConfig::new().value("abc"));
    runtime.dispatch_event(&key(KeyCode::A, true, false));
    runtime.dispatch_event(&key(KeyCode::Left, false, false));
    assert_eq!(input(&mut runtime).caret_grapheme_index(), 0);
    assert!(input(&mut runtime).selection().is_none());
    runtime.dispatch_event(&key(KeyCode::A, true, false));
    runtime.dispatch_event(&key(KeyCode::Right, false, false));
    assert_eq!(input(&mut runtime).caret_grapheme_index(), 3);
}

#[test]
fn read_only_preserves_selection_copy_and_suppresses_all_mutation_paths() {
    let mut runtime = runtime(
        InputConfig::new()
            .value("中文e\u{301}")
            .read_only(true)
            .allow_clear(true),
    );
    assert!(runtime.focused().is_some());
    runtime.dispatch_event(&key(KeyCode::A, true, false));
    let copy = runtime.dispatch_event(&key(KeyCode::C, true, false));
    assert_eq!(
        copy.clipboard_commands,
        vec![ClipboardCommand::Write("中文e\u{301}".into())]
    );
    for event in [
        UiEvent::Text(TextEvent::new("覆盖")),
        UiEvent::Clipboard(ClipboardEvent::Paste("覆盖".into())),
        UiEvent::Clipboard(ClipboardEvent::Cut),
        UiEvent::Ime(ImeEvent::Commit("覆盖".into())),
        key(KeyCode::Backspace, true, false),
        key(KeyCode::Delete, false, false),
        key(KeyCode::X, true, false),
        key(KeyCode::V, true, false),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
    assert_eq!(input(&mut runtime).value(), "中文e\u{301}");
    assert!(input(&mut runtime).clear_button_rect().is_none());
    assert!(
        input(&mut runtime)
            .replace_grapheme_range(0, 1, "x")
            .is_err()
    );
    assert!(
        runtime
            .dispatch_event(&key(KeyCode::Right, false, false))
            .ime_candidate_area
            .is_none()
    );
}

#[test]
fn single_line_paste_flattens_line_breaks_and_textarea_keeps_lines() {
    let mut single = runtime(InputConfig::new());
    single.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "a\r\nb\nc".into(),
    )));
    assert_eq!(input(&mut single).value(), "a b c");
    let mut multi = runtime(InputConfig {
        input_type: InputType::Textarea,
        ..Default::default()
    });
    multi.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("a\nb\nc".into())));
    assert_eq!(input(&mut multi).value(), "a\nb\nc");
    multi.dispatch_event(&key(KeyCode::Z, true, false));
    assert_eq!(input(&mut multi).value(), "");
}

#[test]
fn password_has_no_plaintext_history_and_old_config_defaults_to_editable() {
    let mut runtime = runtime(InputConfig {
        input_type: InputType::Password,
        ..Default::default()
    });
    text(&mut runtime, "secret");
    assert!(
        runtime
            .dispatch_event(&key(KeyCode::Z, true, false))
            .consumed
    );
    assert_eq!(input(&mut runtime).value(), "secret");
    assert!(!input(&mut runtime).undo_text());
    assert!(!format!("{:?}", input(&mut runtime).history).contains("secret"));
    let mut old = serde_json::to_value(InputConfig::new()).unwrap();
    old.as_object_mut().unwrap().remove("read_only");
    assert!(
        !serde_json::from_value::<InputConfig>(old)
            .unwrap()
            .read_only
    );
}
