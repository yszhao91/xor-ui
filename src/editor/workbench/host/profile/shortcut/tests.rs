//! 提示与原分派的首匹配模式规则一致，不能展示被其它命令占用的键。
use super::*;

#[test]
fn command_hint_uses_current_mode_and_hides_shadowed_compatibility_binding() {
    let bindings = [
        EditorCommandShortcut::new(KeyCode::Space, "select").in_modes(&["direct"]),
        EditorCommandShortcut::new(KeyCode::Q, "rotate").in_modes(&["direct"]),
        EditorCommandShortcut::new(KeyCode::Q, "select"),
        EditorCommandShortcut::new(KeyCode::R, "rectangle").in_modes(&["direct"]),
        EditorCommandShortcut::new(KeyCode::R, "repeat"),
    ];
    let find =
        |command, mode| EditorCommandShortcut::for_command(&bindings, command, mode).map(|b| b.key);
    assert_eq!(find("select", "direct"), Some(KeyCode::Space));
    assert_eq!(find("select", "object"), Some(KeyCode::Q));
    assert_eq!(find("rotate", "object"), None);
    assert_eq!(find("repeat", "direct"), None);
    assert_eq!(find("repeat", "object"), Some(KeyCode::R));
}
