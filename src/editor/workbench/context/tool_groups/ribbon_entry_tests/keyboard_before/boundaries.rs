//! 宽Ribbon实际焦点撤销与宿主快捷键；沿同一Runtime和原命令出口。
use super::*;
use crate::EditorCommandShortcut;

#[test]
fn wide_ribbon_keyboard_after_real_focus_hover_window_blur_and_fresh_pointer() {
    let mut runtime = fixture();
    first_pointer_action(&mut runtime);
    let id = root(&mut runtime).toolbar.focus_id();
    assert_eq!(runtime.focused(), Some(id), "必须先有原指针请求的实际焦点");
    assert_eq!(
        root(&mut runtime).toolbar.focus_indicator_key(),
        Some(FIRST)
    );
    let rect = root(&mut runtime).toolbar_item_rect(FIRST).unwrap();
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    dispatch(&mut runtime, UiEvent::pointer_move(point));
    assert_eq!(root(&mut runtime).toolbar.hovered_key(), Some(FIRST));
    assert!(take_commands(&mut runtime).is_empty());
    dispatch(&mut runtime, UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(runtime.focused(), None);
    assert!(root(&mut runtime).toolbar.focus_indicator_key().is_none());
    assert!(root(&mut runtime).toolbar.hovered_key().is_none());
    key(&mut runtime, KeyCode::Enter, false, false);
    key(&mut runtime, KeyCode::Space, false, false);
    assert!(
        take_commands(&mut runtime).is_empty(),
        "旧工具焦点不能重放动作"
    );
    // 失焦时全局Space仍可执行原合法播放逻辑；这里只禁止旧工具栏命令。
    dispatch(&mut runtime, UiEvent::Window(WindowEvent::Focused));
    first_pointer_action(&mut runtime);
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(
        root(&mut runtime).toolbar.focus_indicator_key(),
        Some(FIRST)
    );
}

const HOST_BINDINGS: &[EditorCommandShortcut] = &[
    EditorCommandShortcut::new(KeyCode::Enter, "keyboard-probe/host-enter"),
    EditorCommandShortcut::new(KeyCode::Space, "keyboard-probe/host-space"),
    EditorCommandShortcut::command(KeyCode::S, false, "keyboard-probe/host-save"),
];

#[test]
fn wide_ribbon_keyboard_after_local_confirmation_wins_and_host_ctrl_shortcut_runs_once() {
    let mut runtime = fixture();
    let w = root(&mut runtime);
    let mut profile = w.profile;
    profile.interaction.shortcuts = HOST_BINDINGS;
    // 使用原领域贡献入口，同时更新原宿主和原State的配置，不造第二快捷键目录。
    w.install_document_ui_profile(profile);
    frame(&mut runtime);
    first_pointer_action(&mut runtime);
    let id = root(&mut runtime).toolbar.focus_id();
    assert_eq!(runtime.focused(), Some(id));
    for code in [KeyCode::Enter, KeyCode::Space] {
        key(&mut runtime, code, false, false);
        assert_eq!(take_commands(&mut runtime), ["keyboard-probe/first"]);
        key(&mut runtime, code, false, true);
        dispatch(
            &mut runtime,
            UiEvent::Keyboard(KeyboardEvent::new(code, KeyboardEventType::Up)),
        );
        assert!(
            take_commands(&mut runtime).is_empty(),
            "repeat/尾Up不能泄漏到宿主确认键"
        );
    }
    assert!(!root(&mut runtime).read_state(|state| state.play_mode));
    for repeat in [false, true] {
        let mut event = KeyboardEvent::new(KeyCode::S, KeyboardEventType::Down);
        event.ctrl = true;
        event.repeat = repeat;
        dispatch(&mut runtime, UiEvent::Keyboard(event));
        let commands = take_commands(&mut runtime);
        if repeat {
            assert!(commands.is_empty());
        } else {
            assert_eq!(commands, ["keyboard-probe/host-save"]);
        }
    }
    let mut up = KeyboardEvent::new(KeyCode::S, KeyboardEventType::Up);
    up.ctrl = true;
    dispatch(&mut runtime, UiEvent::Keyboard(up));
    assert!(take_commands(&mut runtime).is_empty());
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(
        root(&mut runtime).toolbar.focus_indicator_key(),
        Some(FIRST)
    );
}
