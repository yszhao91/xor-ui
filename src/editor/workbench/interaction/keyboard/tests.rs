//! 原生字符路径必须与键盘路径共享宿主绑定，且不抢占文本编辑。

use super::*;
use crate::EditorCommandShortcut;

fn workbench() -> EditorWorkbench {
    const SHORTCUTS: &[EditorCommandShortcut] = &[
        EditorCommandShortcut::new(KeyCode::F, "host/focus"),
        EditorCommandShortcut::command(KeyCode::S, false, "host/save"),
    ];
    let mut profile = EditorWorkbenchProfile::default();
    profile.interaction.shortcuts = SHORTCUTS;
    EditorWorkbench::new_with_profile(960.0, 640.0, profile)
}

#[test]
fn native_character_shortcut_queues_host_command_once() {
    let mut workbench = workbench();
    let mut ctx = xor_ui::core::EventCtx::default();
    assert_eq!(
        workbench.handle_text_shortcut(&mut ctx, &TextEvent::new("f")),
        EventPropagation::Stop
    );
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "host/focus");
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn native_character_shortcut_does_not_steal_text_or_command_chords() {
    let mut workbench = workbench();
    let mut ctx = xor_ui::core::EventCtx::default();
    workbench.with_state(|state| state.console_input.focused = true);
    assert_eq!(
        workbench.handle_text_shortcut(&mut ctx, &TextEvent::new("f")),
        EventPropagation::Continue
    );
    assert!(workbench.take_host_commands().is_empty());
    workbench.with_state(|state| state.console_input.focused = false);
    workbench.handle_text_shortcut(&mut ctx, &TextEvent::new("s"));
    workbench.handle_text_shortcut(&mut ctx, &TextEvent::new("中文"));
    assert!(workbench.take_host_commands().is_empty());
}
