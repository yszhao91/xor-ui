//! 编辑器内 Console 的聚焦与统一文本输入回归测试。

use super::*;
use xor_ui::ImeEvent;

#[test]
fn editor_workbench_console_accepts_spaces_with_ime_enabled() {
    let mut workbench = EditorWorkbench::new(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("console"));
    let content = workbench
        .console_content_rect()
        .expect("active console content");
    let input = EditorWorkbench::console_input_rect(content);
    workbench.handle_event(&UiEvent::pointer_click(Point::new(
        input.x + 10.0,
        input.y + input.height / 2.0,
    )));
    workbench.handle_event(&UiEvent::Ime(ImeEvent::Enabled));
    workbench.handle_event(&UiEvent::Ime(ImeEvent::Commit("run".to_string())));
    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::Space)),
        EventPropagation::Stop
    );
    workbench.handle_event(&UiEvent::Ime(ImeEvent::Commit("scene.query".to_string())));
    assert_eq!(
        workbench.state_snapshot().console_input.value(),
        "run scene.query"
    );
}

#[test]
fn window_console_command_opens_tab_and_focuses_command_input() {
    let mut workbench = EditorWorkbench::new(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut ctx = xor_ui::core::EventCtx::default();

    workbench.apply_menu_result(&mut ctx, Some("window/console".to_string()), None);

    assert!(workbench.console_content_rect().is_some());
    assert!(workbench.state_snapshot().console_input.focused);
}
