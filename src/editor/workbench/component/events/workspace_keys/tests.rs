//! 工作台产品分区/快捷键经过同一 UiRuntime 验证，不只验证组件存在。
use super::*;
use crate::core::UiRuntime;
fn profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        compact_shell: true,
        custom_window_chrome: true,
        terminal_enabled: true,
        brand_width: 48.0,
        sidebar_settings_command: Some("edit/editor_settings"),
        sidebar_panel_keys: &["hierarchy", "project", "tools", "ai_assistant"],
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            show_tool_shelf: true,
            start_bottom_panel_open: false,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn key(key: KeyCode, shift: bool) -> UiEvent {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = true;
    event.shift = shift;
    UiEvent::Keyboard(event)
}
#[test]
fn new_terminal_shortcut_creates_independent_buffers_and_cycles_existing_sessions() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440.0, 900.0, profile()));
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    let first = wb(&mut runtime).terminal_handle();
    first.push_output(b"first-only");
    runtime.dispatch_event(&key(KeyCode::Backquote, true));
    let second = wb(&mut runtime).terminal_handle();
    second.push_output(b"second-only");
    assert_eq!(wb(&mut runtime).terminal_handles().len(), 2);
    assert!(!first.contents().contains("second-only"));
    assert!(!second.contents().contains("first-only"));
    runtime.dispatch_event(&key(KeyCode::PageUp, false));
    assert!(
        wb(&mut runtime)
            .terminal_handle()
            .contents()
            .contains("first-only")
    );
    runtime.dispatch_event(&key(KeyCode::PageDown, false));
    assert!(
        wb(&mut runtime)
            .terminal_handle()
            .contents()
            .contains("second-only")
    );
}
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn compact_shell_matches_partition_dimensions_and_visibility_preserves_tree() {
    let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    assert_eq!(workbench.menu_bar_rect().height, 35.0);
    assert_eq!(workbench.toolbar_rect().height, 0.0);
    assert_eq!(workbench.dock_bounds().x, 48.0);
    assert_eq!(workbench.dock_bounds().y, 35.0);
    assert_eq!(workbench.status_bar_rect().height, 22.0);
    assert!(
        !workbench
            .sidebar_tabs_keys
            .iter()
            .any(|key| matches!(key.as_str(), "console" | "output_log" | "terminal"))
    );
    let before = serde_json::to_string(&workbench.dock_layout_snapshot()).unwrap();
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&key(KeyCode::B, false));
    assert_eq!(wb(&mut runtime).hidden_dock_panels().len(), 1);
    assert_eq!(
        serde_json::to_string(&wb(&mut runtime).dock_layout_snapshot()).unwrap(),
        before
    );
    runtime.dispatch_event(&key(KeyCode::B, false));
    assert!(wb(&mut runtime).hidden_dock_panels().is_empty());
}
#[test]
fn terminal_shortcut_focuses_actual_component_and_toggles_without_losing_session() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440.0, 900.0, profile()));
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    let id = wb(&mut runtime).read_state(|state| state.terminal.id());
    assert_eq!(runtime.focused(), Some(id));
    let handle = wb(&mut runtime).terminal_handle();
    assert!(
        handle
            .take_requests()
            .contains(&crate::TerminalRequest::Start)
    );
    handle.push_output(b"persistent-output");
    runtime.dispatch_event(&key(KeyCode::B, false));
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    assert!(wb(&mut runtime).terminal_rect().is_none());
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    assert_eq!(runtime.focused(), Some(id));
    assert!(
        wb(&mut runtime)
            .terminal_handle()
            .contents()
            .contains("persistent-output")
    );
}
#[test]
fn fixed_settings_uses_original_settings_action_once() {
    let mut workbench = EditorWorkbench::new_with_profile(800.0, 600.0, profile());
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let settings = workbench
        .sidebar_tabs
        .item_rect("sidebar/settings")
        .unwrap();
    assert!(settings.bottom() <= 578.0);
    let point = Point::new(settings.x + 20.0, settings.y + 20.0);
    let mut runtime = UiRuntime::new(workbench);
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        actions.extend(runtime.dispatch_event(&event).application_actions);
    }
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].name, crate::EDITOR_SETTINGS_OPEN_ACTION);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
#[test]
fn diagnostic_commands_use_one_bottom_panel_and_actual_focus_owners() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440.0, 900.0, profile()));
    runtime.dispatch_event(&key(KeyCode::Y, true));
    let terminal = wb(&mut runtime).read_state(|state| state.terminal.id());
    assert_eq!(runtime.focused(), Some(terminal));
    runtime.dispatch_event(&key(KeyCode::Backquote, false));
    runtime.dispatch_event(&key(KeyCode::U, true));
    let wb = wb(&mut runtime);
    assert!(!wb.dock_layout.contains_tab_key("console"));
    let console_group = wb.dock_layout.panel_for_tab("terminal").unwrap();
    assert_eq!(
        wb.dock_layout.panel_for_tab("terminal").as_deref(),
        Some(console_group.as_str())
    );
    assert_eq!(
        wb.dock_layout.panel_for_tab("output_log").as_deref(),
        Some(console_group.as_str())
    );
    assert_ne!(
        wb.dock_layout.panel_for_tab("project").as_deref(),
        Some(console_group.as_str())
    );
}
