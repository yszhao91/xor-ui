//! 通用自定义编辑器的真实Runtime工具键；不依赖CAD业务ID或放宽文字焦点。
use crate::{
    Component, EditorCommandShortcut, EditorWorkbench, EditorWorkbenchProfile, KeyCode,
    SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId, SceneToolMode, SceneViewMode,
    SemanticIcon, Theme, Transform2D, UIRenderContext, UiEvent, UiRuntime,
};

fn fixture(preserve: bool) -> UiRuntime {
    const MODES: &[&str] = &["native_surface"];
    const KEYS: &[EditorCommandShortcut] = &[
        EditorCommandShortcut::new(KeyCode::R, "host/rectangle").in_modes(MODES),
        EditorCommandShortcut::new(KeyCode::Space, "host/select").in_modes(MODES),
    ];
    fn tool(command: &str) -> Option<SceneToolMode> {
        match command {
            "host/rectangle" => Some(SceneToolMode::Rect),
            "host/select" => Some(SceneToolMode::Select),
            _ => None,
        }
    }
    let mut profile = EditorWorkbenchProfile::default();
    profile.interaction.auto_activate_sketch_mode = true;
    profile.interaction.shortcuts = KEYS;
    profile.interaction.menu_tool_resolver = Some(tool);
    let mut workbench = EditorWorkbench::new_with_profile(1000., 700., profile);
    let mut descriptor = SceneEditModeDescriptor::new(
        SceneEditModeId::new("native_surface"),
        "原生曲面编辑",
        SemanticIcon::Frame,
    )
    .default_tool(SceneToolMode::Select)
    .view_mode(SceneViewMode::ThreeD);
    if preserve {
        descriptor = descriptor.capabilities([SceneEditCapability::PRESERVE_TOOL_CONTEXT]);
    }
    workbench.register_scene_edit_mode(descriptor);
    assert!(workbench.enter_scene_edit_mode(SceneEditModeId::new("native_surface")));
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1000,
        700,
        Theme::light(),
    ));
    runtime
}
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn declared_native_tool_context_keeps_mode_view_and_runtime_space_returns_to_select() {
    let mut runtime = fixture(true);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::R));
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Rect);
    assert_eq!(
        root(&mut runtime).scene_edit_mode().as_str(),
        "native_surface"
    );
    assert_eq!(root(&mut runtime).scene_view_mode(), SceneViewMode::ThreeD);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Space));
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Select);
    assert_eq!(
        root(&mut runtime).scene_edit_mode().as_str(),
        "native_surface"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn undeclared_legacy_tools_still_activate_parameter_sketch_and_two_d_view() {
    let mut runtime = fixture(false);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::R));
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Rect);
    assert_eq!(
        root(&mut runtime).scene_edit_mode(),
        SceneEditModeId::SKETCH
    );
    assert_eq!(root(&mut runtime).scene_view_mode(), SceneViewMode::TwoD);
}
