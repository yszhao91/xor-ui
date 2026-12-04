//! 宿主快捷键边界：修饰键、自动重复、焦点与运行键。
use super::*;

fn workbench() -> EditorWorkbench {
    const BINDINGS: &[crate::EditorCommandShortcut] = &[
        crate::EditorCommandShortcut::new(KeyCode::F5, "runtime/toggle_play"),
        crate::EditorCommandShortcut::command(KeyCode::D, false, "edit/duplicate"),
        crate::EditorCommandShortcut::command(KeyCode::Z, true, "edit/redo"),
    ];
    let mut profile = EditorWorkbenchProfile::default();
    profile.interaction.shortcuts = BINDINGS;
    profile.interaction.runtime_controls = true;
    profile.runtime_toggle_fallback_key = None;
    EditorWorkbench::new_with_profile(960.0, 640.0, profile)
}

#[test]
fn repeated_runtime_and_authoring_shortcuts_do_not_execute_again() {
    let mut workbench = workbench();
    let mut ctx = crate::EventCtx::default();
    for (key, ctrl) in [(KeyCode::F5, false), (KeyCode::D, true)] {
        let event = KeyboardEvent {
            key,
            ctrl,
            repeat: true,
            event_type: KeyboardEventType::Down,
            shift: false,
            alt: false,
            meta: false,
        };
        assert_eq!(
            workbench.handle_keyboard_event(&mut ctx, &event),
            EventPropagation::Stop
        );
        assert!(workbench.take_host_commands().is_empty());
    }
}

#[test]
fn alt_chords_and_input_focus_do_not_trigger_authoring_commands() {
    let mut workbench = workbench();
    let mut ctx = crate::EventCtx::default();
    let mut event = KeyboardEvent {
        key: KeyCode::D,
        ctrl: true,
        repeat: false,
        event_type: KeyboardEventType::Down,
        shift: false,
        alt: true,
        meta: false,
    };
    workbench.handle_keyboard_event(&mut ctx, &event);
    assert!(workbench.take_host_commands().is_empty());
    event.alt = false;
    workbench.with_state(|state| state.project_search.focused = true);
    workbench.handle_keyboard_event(&mut ctx, &event);
    assert!(workbench.take_host_commands().is_empty());
    workbench.with_state(|state| state.project_search.focused = false);
    workbench.handle_keyboard_event(&mut ctx, &event);
    assert_eq!(workbench.take_host_commands()[0].key, "edit/duplicate");
}

#[test]
fn declared_play_key_has_no_hidden_space_alias_and_redo_supports_shift_z() {
    let mut workbench = workbench();
    let mut ctx = crate::EventCtx::default();
    workbench.handle_key_down(KeyCode::Space);
    assert!(!workbench.read_state(|state| state.play_mode));
    let event = KeyboardEvent {
        key: KeyCode::Z,
        ctrl: true,
        repeat: false,
        event_type: KeyboardEventType::Down,
        shift: true,
        alt: false,
        meta: false,
    };
    workbench.handle_keyboard_event(&mut ctx, &event);
    assert_eq!(workbench.take_host_commands()[0].key, "edit/redo");
}
