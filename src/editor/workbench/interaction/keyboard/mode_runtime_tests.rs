//! 同键不同编辑模式与菜单禁用资格，沿原Runtime事件和原宿主命令验证。
use super::*;
use crate::{EditorCommandShortcut as B, EditorMenuItemState, Theme, UiRuntime};

fn fixture(mode: &'static str) -> UiRuntime {
    const DIRECT: &[&str] = &["direct"];
    const SKETCH: &[&str] = &["sketch"];
    const KEYS: &[B] = &[
        B::new(KeyCode::R, "host/scale").in_modes(DIRECT),
        B::new(KeyCode::R, "host/repeat"),
        B::new(KeyCode::E, "host/rotate").in_modes(DIRECT),
        B::new(KeyCode::E, "host/extrude").in_modes(SKETCH),
    ];
    let mut profile = EditorWorkbenchProfile::default();
    profile.interaction.shortcuts = KEYS;
    let mut workbench = EditorWorkbench::new_with_profile(960.0, 640.0, profile);
    if mode != "object" {
        workbench.register_scene_edit_mode(SceneEditModeDescriptor::new(
            SceneEditModeId::new(mode),
            mode,
            crate::SemanticIcon::Pointer,
        ));
        workbench.enter_scene_edit_mode(SceneEditModeId::new(mode));
    }
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(960, 640, Theme::light()));
    runtime
}
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn runtime_resolves_same_key_using_active_mode_before_global_fallback() {
    for (mode, expected_r, expected_e) in [
        ("direct", "host/scale", Some("host/rotate")),
        ("sketch", "host/repeat", Some("host/extrude")),
        ("object", "host/repeat", None),
    ] {
        let mut runtime = fixture(mode);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::R));
        let commands = root(&mut runtime).take_host_commands();
        assert_eq!(commands.len(), 1, "{mode}");
        assert_eq!(commands[0].key, expected_r);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::E));
        let commands = root(&mut runtime).take_host_commands();
        assert_eq!(
            commands.first().map(|c| c.key.as_str()),
            expected_e,
            "{mode}"
        );
    }
}
#[test]
fn runtime_shortcut_cannot_bypass_original_menu_disabled_state() {
    let mut runtime = fixture("direct");
    root(&mut runtime).set_document_menu_item_states(vec![EditorMenuItemState {
        command: "host/scale".into(),
        disabled: true,
        checked: false,
    }]);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::R));
    assert!(root(&mut runtime).take_host_commands().is_empty());
    root(&mut runtime).set_document_menu_item_states(vec![EditorMenuItemState {
        command: "host/scale".into(),
        disabled: false,
        checked: false,
    }]);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::R));
    assert_eq!(root(&mut runtime).take_host_commands()[0].key, "host/scale");
}
