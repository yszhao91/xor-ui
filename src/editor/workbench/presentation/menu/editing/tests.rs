//! 顶部菜单经过真实 Runtime、原输入历史及各面板消费者，禁止错误作者回退。
use super::*;
use crate::core::{ClipboardEvent, ImeEvent};
use crate::{ClipboardCommand, Theme, UiRuntime};

fn menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", "编辑").children(
            [
                "undo",
                "redo",
                "cut",
                "copy",
                "paste",
                "select_all",
                "delete",
                "duplicate",
            ]
            .into_iter()
            .map(|key| MenuItem::new(key, key))
            .collect(),
        ),
    ]
}
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}
fn click(runtime: &mut UiRuntime, point: Point) -> crate::RuntimeOutcome {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
fn menu_click(runtime: &mut UiRuntime, command: &str) -> crate::RuntimeOutcome {
    let rect = wb(runtime).menu.command_rect(command).expect(command);
    click(
        runtime,
        Point::new(rect.x + 8.0, rect.y + rect.height * 0.5),
    )
}
fn open(runtime: &mut UiRuntime) {
    menu_click(runtime, "edit");
    assert!(wb(runtime).visible_menu_open());
}
fn runtime() -> UiRuntime {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(menus),
        ..Default::default()
    };
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440., 900., profile));
    render(&mut runtime);
    let point = wb(&mut runtime).read_state(|s| {
        let (x, y) = s.hierarchy_search.transform.local_to_world(40., 16.);
        Point::new(x, y)
    });
    click(&mut runtime, point);
    runtime
}
fn disabled(runtime: &mut UiRuntime, key: &str) -> bool {
    wb(runtime)
        .menu
        .items
        .iter()
        .find(|m| m.key == "edit")
        .unwrap()
        .children
        .iter()
        .find(|m| m.key == key)
        .unwrap()
        .disabled
}

#[test]
fn focused_input_menu_undo_redo_override_scene_state_and_preserve_focus() {
    let mut runtime = runtime();
    let focus = runtime.focused();
    wb(&mut runtime).set_menu_item_states(vec![EditorMenuItemState {
        command: "edit/undo".into(),
        disabled: true,
        checked: false,
    }]);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("中文")));
    open(&mut runtime);
    assert_eq!(runtime.focused(), focus);
    assert!(!disabled(&mut runtime, "undo"));
    assert!(disabled(&mut runtime, "duplicate"));
    menu_click(&mut runtime, "edit/undo");
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.hierarchy_search.value().to_string()),
        ""
    );
    assert_eq!(runtime.focused(), focus);
    assert!(!wb(&mut runtime).visible_menu_open());
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    open(&mut runtime);
    assert!(!disabled(&mut runtime, "redo"));
    menu_click(&mut runtime, "edit/redo");
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.hierarchy_search.value().to_string()),
        "中文"
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn menu_clipboard_actions_preserve_selection_and_original_input_history() {
    let mut runtime = runtime();
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("可复制")));
    open(&mut runtime);
    menu_click(&mut runtime, "edit/select_all");
    open(&mut runtime);
    assert!(!disabled(&mut runtime, "copy"));
    assert_eq!(
        menu_click(&mut runtime, "edit/copy").clipboard_commands,
        vec![ClipboardCommand::Write("可复制".into())]
    );
    open(&mut runtime);
    let cut = menu_click(&mut runtime, "edit/cut");
    assert_eq!(
        cut.clipboard_commands,
        vec![ClipboardCommand::Write("可复制".into())]
    );
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.hierarchy_search.value().to_string()),
        ""
    );
    open(&mut runtime);
    assert_eq!(
        menu_click(&mut runtime, "edit/paste").clipboard_commands,
        vec![ClipboardCommand::Read]
    );
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "粘贴\n单行".into(),
    )));
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.hierarchy_search.value().to_string()),
        "粘贴 单行"
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn readonly_password_and_ime_never_fall_through_to_scene_history() {
    let mut runtime = runtime();
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("secret")));
    wb(&mut runtime).with_state(|s| s.hierarchy_search.config.read_only = true);
    open(&mut runtime);
    assert!(disabled(&mut runtime, "undo") && disabled(&mut runtime, "paste"));
    menu_click(&mut runtime, "edit/undo");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    let copied = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    assert_eq!(
        copied.clipboard_commands,
        vec![ClipboardCommand::Write("secret".into())]
    );
    wb(&mut runtime).with_state(|s| {
        s.hierarchy_search.config.read_only = false;
        s.hierarchy_search.config.input_type = crate::InputType::Password;
    });
    open(&mut runtime);
    assert!(disabled(&mut runtime, "copy") && disabled(&mut runtime, "undo"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    wb(&mut runtime).with_state(|s| s.hierarchy_search.config.input_type = crate::InputType::Text);
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("pin".into(), Some(3))));
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Delete));
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.hierarchy_search.value().to_string()),
        "secret"
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn document_edit_menu_uses_original_title_revision_and_undo_author() {
    let mut runtime = runtime();
    wb(&mut runtime).open_text_document("notes.md", "saved".into());
    render(&mut runtime);
    let point = wb(&mut runtime).read_state(|s| {
        let (x, y) = s.text_documents["notes.md"]
            .input
            .transform
            .local_to_world(20., 16.);
        Point::new(x, y)
    });
    click(&mut runtime, point);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("改")));
    let changed = wb(&mut runtime)
        .text_document_snapshot("notes.md")
        .unwrap()
        .0;
    assert_ne!(changed, "saved");
    open(&mut runtime);
    menu_click(&mut runtime, "edit/undo");
    assert_eq!(
        wb(&mut runtime)
            .text_document_snapshot("notes.md")
            .unwrap()
            .0,
        "saved"
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn terminal_global_edit_menu_never_converts_copy_or_undo_into_shell_control_bytes() {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(menus),
        compact_shell: true,
        terminal_enabled: true,
        ..Default::default()
    };
    let mut runtime = UiRuntime::new(EditorWorkbench::new_with_profile(1440., 900., profile));
    runtime.dispatch_event(&EditorWorkbench::workspace_shortcut_event("terminal/toggle").unwrap());
    let handle = wb(&mut runtime).terminal_handle();
    handle.set_status(true, "PowerShell");
    handle.take_requests();
    handle.push_output("终端内容".as_bytes());
    open(&mut runtime);
    assert!(
        disabled(&mut runtime, "undo")
            && disabled(&mut runtime, "cut")
            && disabled(&mut runtime, "delete")
    );
    assert!(disabled(&mut runtime, "copy"));
    menu_click(&mut runtime, "edit/select_all");
    open(&mut runtime);
    assert_eq!(
        menu_click(&mut runtime, "edit/copy").clipboard_commands,
        vec![ClipboardCommand::Write("终端内容".into())]
    );
    assert!(
        handle
            .take_requests()
            .iter()
            .all(|r| !matches!(r, crate::TerminalRequest::Input(_)))
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn leaving_text_focus_restores_host_availability_and_does_not_reuse_cached_clipboard_owner() {
    let mut runtime = runtime();
    wb(&mut runtime).set_menu_item_states(vec![EditorMenuItemState {
        command: "edit/undo".into(),
        disabled: true,
        checked: false,
    }]);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("changed")));
    open(&mut runtime);
    assert!(!disabled(&mut runtime, "undo"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    let scene = wb(&mut runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "scene")
        .unwrap()
        .1;
    click(
        &mut runtime,
        Point::new(scene.x + scene.width * 0.5, scene.y + scene.height * 0.5),
    );
    open(&mut runtime);
    assert!(disabled(&mut runtime, "undo") && disabled(&mut runtime, "paste"));
    menu_click(&mut runtime, "edit/paste");
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
