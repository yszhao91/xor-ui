//! 经原UiRuntime拖动与切换，验证终端唯一身份、侧栏投影和布局往返。
use super::view_regions::ViewRegion;
use super::*;
use crate::core::UiRuntime;
fn profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        compact_shell: true,
        terminal_enabled: true,
        sidebar_panel_keys: &["hierarchy", "tools", "project", "ai_assistant"],
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            show_tool_shelf: true,
            start_bottom_panel_open: false,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn ready() -> EditorWorkbench {
    let mut w = EditorWorkbench::new_with_profile(1440.0, 900.0, profile());
    w.update_transform(&Transform2D::identity());
    w.layout();
    w
}
fn click(runtime: &mut UiRuntime, p: Point) {
    for event in [
        UiEvent::pointer_down(p),
        UiEvent::pointer_up(p),
        UiEvent::pointer_click(p),
    ] {
        runtime.dispatch_event(&event);
    }
}
#[test]
fn drag_terminal_to_sidebar_and_back_keeps_session_and_restores_actual_membership() {
    let mut w = ready();
    w.show_panel_raw("console");
    w.layout();
    let terminal_group = w.dock_layout.panel_for_tab("terminal").unwrap();
    assert_eq!(
        w.dock_layout.panel_for_tab("output_log"),
        Some(terminal_group.clone())
    );
    assert!(!w.dock_layout.contains_tab_key("console"));
    let bounds = w.dock_layout.tab_header_rect("terminal").unwrap();
    let side = w.dock_layout.panel_rect("hierarchy").unwrap();
    let handle = w.terminal_handle();
    handle.push_output(b"same-pty-buffer");
    let mut runtime = UiRuntime::new(w);
    for event in [
        UiEvent::pointer_down(Point::new(bounds.x + bounds.width / 2.0, bounds.y + 16.0)),
        UiEvent::pointer_move(Point::new(side.x + 80.0, side.y + 16.0)),
        UiEvent::pointer_up(Point::new(side.x + 80.0, side.y + 16.0)),
    ] {
        runtime.dispatch_event(&event);
    }
    let w = wb(&mut runtime);
    w.layout();
    assert_eq!(w.view_region("terminal"), ViewRegion::PrimarySidebar);
    assert!(w.sidebar_tabs_keys.iter().any(|key| key == "terminal"));
    assert!(w.activate_sidebar_panel("tools"));
    assert!(w.activate_sidebar_panel("terminal"));
    assert_eq!(
        w.dock_layout.panel_for_tab("terminal"),
        w.dock_layout.panel_for_tab("hierarchy")
    );
    assert!(w.terminal_handle().contents().contains("same-pty-buffer"));
    handle.push_output(b"-after-switch");
    assert!(w.terminal_handle().contents().contains("after-switch"));
    let snapshot = w.dock_layout_snapshot().unwrap();
    w.restore_dock_layout(snapshot).unwrap();
    assert_eq!(w.view_region("terminal"), ViewRegion::PrimarySidebar);
    let side = w.dock_layout.panel_rect("hierarchy").unwrap();
    let output_id = w.dock_layout.panel_for_tab("output_log").unwrap();
    let bottom = w.dock_layout.panel_rect(&output_id).unwrap();
    let start = Point::new(side.x + 45.0, side.y + 16.0);
    let end = Point::new(bottom.x + 80.0, bottom.y + 16.0);
    for event in [
        UiEvent::pointer_down(start),
        UiEvent::pointer_move(end),
        UiEvent::pointer_up(end),
    ] {
        runtime.dispatch_event(&event);
    }
    let w = wb(&mut runtime);
    w.layout();
    assert_eq!(w.view_region("terminal"), ViewRegion::Panel);
    assert!(!w.sidebar_tabs_keys.iter().any(|key| key == "terminal"));
    assert!(w.terminal_handle().contents().contains("same-pty-buffer"));
    assert!(
        !handle
            .take_requests()
            .contains(&crate::TerminalRequest::Stop)
    );
    assert_eq!(w.terminal_handles().len(), 1);
}
#[test]
fn terminal_header_creates_independent_session_and_hide_keeps_both() {
    let mut w = ready();
    w.show_panel_raw("terminal");
    w.layout();
    let group = w.dock_layout.panel_for_tab("terminal").unwrap();
    let rect = w.dock_layout.panel_rect(&group).unwrap();
    let first = w.terminal_handle();
    first.push_output(b"first-buffer");
    let mut runtime = UiRuntime::new(w);
    click(
        &mut runtime,
        Point::new(rect.right() - 110.0, rect.y + 16.0),
    );
    assert_eq!(wb(&mut runtime).terminal_handles().len(), 2);
    assert!(
        !wb(&mut runtime)
            .terminal_handle()
            .contents()
            .contains("first-buffer")
    );
    click(&mut runtime, Point::new(rect.right() - 20.0, rect.y + 16.0));
    assert!(wb(&mut runtime).terminal_rect().is_none());
    assert_eq!(wb(&mut runtime).terminal_handles().len(), 2);
    assert!(
        !first
            .take_requests()
            .contains(&crate::TerminalRequest::Stop)
    );
}
#[test]
fn old_console_layout_migrates_in_place_and_keeps_real_terminal_location() {
    let mut w = ready();
    let old = DockNode::new_panel(
        "old-console-group".into(),
        PanelTab::new("console", "控制台"),
    );
    w.restore_dock_layout_with_policy(old, DockRestorePolicy::Legacy { revision: 2 })
        .unwrap();
    assert_eq!(
        w.dock_layout.panel_for_tab("terminal").as_deref(),
        Some("old-console-group")
    );
    assert!(!w.dock_layout.contains_tab_key("console"));
    let root = DockNode::new_split(
        "root".into(),
        crate::SplitDirection::Horizontal,
        0.5,
        DockNode::new_panel("legacy".into(), PanelTab::new("console", "控制台")),
        DockNode::new_panel("actual".into(), PanelTab::new("terminal", "终端")),
    );
    w.restore_dock_layout_with_policy(root, DockRestorePolicy::Legacy { revision: 2 })
        .unwrap();
    assert_eq!(w.all_panels().len(), 1);
    assert_eq!(
        w.dock_layout.panel_for_tab("terminal").as_deref(),
        Some("actual")
    );
}

#[test]
fn inspector_in_sidebar_gets_activity_entry_and_sidebar_toggle_hides_all_its_groups() {
    let mut w = ready();
    w.show_panel_raw("terminal");
    let tab = w.dock_layout.take_tab_by_key("inspector").unwrap();
    assert!(w.dock_layout.attach_tab_relative_to_key(
        tab,
        "hierarchy",
        crate::DockDirection::Right
    ));
    w.layout();
    assert!(w.sidebar_tabs_keys.iter().any(|key| key == "inspector"));
    let inspector = w.dock_layout.panel_for_tab("inspector").unwrap();
    let hierarchy = w.dock_layout.panel_for_tab("hierarchy").unwrap();
    w.apply_region_command(
        &mut crate::core::EventCtx::default(),
        "window/toggle_primary_sidebar",
    );
    assert!(!w.dock_layout.is_panel_visible(&inspector));
    assert!(!w.dock_layout.is_panel_visible(&hierarchy));
    assert!(w.terminal_rect().is_some());
    w.apply_region_command(
        &mut crate::core::EventCtx::default(),
        "window/toggle_primary_sidebar",
    );
    assert!(w.dock_layout.is_panel_visible(&inspector));
    assert!(w.dock_layout.is_panel_visible(&hierarchy));
}

#[test]
fn console_alias_cannot_duplicate_terminal_owned_by_detached_window() {
    let mut w = ready();
    w.show_panel_raw("terminal");
    let tab = w.take_panel("terminal").unwrap();
    let mut detached = w.detached_from(tab, 500.0, 400.0);
    let handle = detached.terminal_handle();
    handle.push_output(b"detached-original");
    assert!(!w.apply_ui_command(&EditorWorkbenchCommand::new("window/show/console")));
    assert!(!w.dock_layout.contains_tab_key("terminal"));
    assert!(detached.dock_layout.contains_tab_key("terminal"));
    let tab = detached.dock_layout.take_tab_by_key("terminal").unwrap();
    assert!(w.reattach_panel(tab));
    assert!(w.terminal_handle().contents().contains("detached-original"));
    assert_eq!(w.terminal_handles().len(), 1);
}

#[test]
fn restored_sidebar_terminal_click_starts_and_focuses_original_powershell_view() {
    let mut w = ready();
    w.show_panel_raw("terminal");
    let tab = w.dock_layout.take_tab_by_key("terminal").unwrap();
    w.dock_layout
        .attach_tab_relative_to_key(tab, "hierarchy", crate::DockDirection::Center);
    let root = w.dock_layout_snapshot().unwrap();
    let mut restored = ready();
    restored.restore_dock_layout(root).unwrap();
    restored.activate_sidebar_panel("tools");
    restored.layout();
    let terminal_id = restored.read_state(|state| state.terminal.id());
    let handle = restored.terminal_handle();
    handle.take_requests();
    let button = restored
        .sidebar_tabs
        .item_rect("sidebar/panel/terminal")
        .unwrap();
    let mut runtime = UiRuntime::new(restored);
    click(&mut runtime, Point::new(button.x + 20.0, button.y + 20.0));
    assert_eq!(runtime.focused(), Some(terminal_id));
    assert!(
        handle
            .take_requests()
            .contains(&crate::TerminalRequest::Start)
    );
    assert_eq!(
        wb(&mut runtime).view_region("terminal"),
        ViewRegion::PrimarySidebar
    );
    assert_eq!(wb(&mut runtime).terminal_handles().len(), 1);
}
