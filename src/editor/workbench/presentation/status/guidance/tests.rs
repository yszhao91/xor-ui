//! 原producer→真实StatusBar及缓存合同；不复制Direct业务提示字符串作为测试实现。
use super::*;
use crate::SemanticIcon;

const COMMAND: &str = "scene/tool_move";
const BINDINGS: &[EditorCommandShortcut] = &[
    EditorCommandShortcut::new(KeyCode::M, COMMAND)
        .in_modes(&["direct"])
        .hint("M"),
    EditorCommandShortcut::new(KeyCode::W, COMMAND)
        .in_modes(&["sketch"])
        .hint("W"),
];

fn resolver(command: &str) -> Option<SceneToolMode> {
    (command == COMMAND).then_some(SceneToolMode::Move)
}
fn fallback(_: SceneToolMode) -> &'static str {
    "原profile的参数工具操作提示"
}
fn descriptor(id: &str, tooltip: &'static str) -> SceneEditModeDescriptor {
    SceneEditModeDescriptor::new(
        SceneEditModeId::new(id.to_owned()),
        "测试模式",
        SemanticIcon::Pointer,
    )
    .tools([SceneEditToolDescriptor::new(
        "move",
        "producer工具名称",
        COMMAND,
        SemanticIcon::Move3D,
    )
    .tooltip(tooltip)])
}
fn fixture() -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.profile.scene.tool_hint_resolver = Some(fallback);
    workbench.profile.interaction.menu_tool_resolver = Some(resolver);
    workbench.profile.interaction.shortcuts = BINDINGS;
    workbench
}
fn activate(workbench: &EditorWorkbench, id: &str) {
    assert!(workbench.enter_scene_edit_mode(SceneEditModeId::new(id.to_owned())));
    workbench.with_state(|state| state.scene_tool = SceneToolMode::Move);
}
fn item(workbench: &EditorWorkbench, key: &str) -> String {
    let item = workbench
        .status_bar
        .items
        .iter()
        .find(|item| item.key == key)
        .unwrap();
    item.value.as_ref().unwrap_or(&item.label).clone()
}
fn expected_from_producer(workbench: &EditorWorkbench) -> (String, String) {
    let mode = workbench.scene_edit_mode_descriptor();
    let tool = &mode.contributed_tools()[0];
    let shortcut =
        EditorCommandShortcut::for_command(BINDINGS, tool.command_key(), mode.id().as_str())
            .unwrap();
    (
        format!(
            "{} ({})",
            tool.label(),
            super::super::super::super::picker::catalog::shortcut_label(shortcut)
        ),
        tool.tooltip_text().to_owned(),
    )
}

#[test]
fn active_contribution_owns_real_status_label_hint_and_actual_mode_shortcut() {
    let mut workbench = fixture();
    assert!(workbench.register_scene_edit_mode(descriptor("direct", "producer专用完整操作指导")));
    activate(&workbench, "direct");
    let expected = expected_from_producer(&workbench);
    workbench.synchronize_status_model();
    assert_eq!(
        (item(&workbench, "tool"), item(&workbench, "guidance")),
        expected
    );
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn mode_change_with_same_tool_restores_original_sketch_hint_and_shortcut_once() {
    let mut workbench = fixture();
    workbench.register_scene_edit_mode(descriptor("direct", "producer专用操作指导"));
    workbench.register_scene_edit_mode(SceneEditModeDescriptor::new(
        SceneEditModeId::SKETCH,
        "原Sketch",
        SemanticIcon::NativeSketch,
    ));
    activate(&workbench, "direct");
    workbench.synchronize_status_model();
    let count = workbench.status_model_rebuilds;
    activate(&workbench, "sketch");
    workbench.synchronize_status_model();
    assert_eq!(item(&workbench, "guidance"), fallback(SceneToolMode::Move));
    assert_eq!(
        item(&workbench, "tool"),
        format!(
            "{} ({})",
            t(SceneToolMode::Move.i18n_key()),
            SceneToolMode::Move.shortcut()
        )
    );
    assert_eq!(workbench.status_model_rebuilds, count + 1);
    workbench.synchronize_status_model();
    assert_eq!(workbench.status_model_rebuilds, count + 1);
}

#[test]
fn replacing_active_contribution_invalidates_status_without_tool_or_mode_change() {
    let mut workbench = fixture();
    workbench.register_scene_edit_mode(descriptor("direct", "首个producer提示"));
    activate(&workbench, "direct");
    workbench.synchronize_status_model();
    let count = workbench.status_model_rebuilds;
    assert!(workbench.register_scene_edit_mode(descriptor("direct", "替换后producer提示")));
    let expected = expected_from_producer(&workbench);
    workbench.synchronize_status_model();
    assert_eq!(
        (item(&workbench, "tool"), item(&workbench, "guidance")),
        expected
    );
    assert_eq!(workbench.status_model_rebuilds, count + 1);
    workbench.synchronize_status_model();
    assert_eq!(workbench.status_model_rebuilds, count + 1);
}

#[test]
fn empty_hint_keeps_original_profile_and_unbound_contribution_does_not_invent_key() {
    let mut workbench = fixture();
    workbench.register_scene_edit_mode(descriptor("direct", ""));
    activate(&workbench, "direct");
    workbench.profile.interaction.shortcuts = &[];
    let mode = workbench.scene_edit_mode_descriptor();
    workbench.synchronize_status_model();
    assert_eq!(item(&workbench, "guidance"), fallback(SceneToolMode::Move));
    assert_eq!(
        item(&workbench, "tool"),
        mode.contributed_tools()[0].label()
    );
    assert!(workbench.take_host_commands().is_empty());
}
