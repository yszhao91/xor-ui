//! 同一原Runtime/目录页的来源失效；Arc只证明UI发布页，不声称磁盘身份。
use super::files::{file_runtime, palette};
use super::*;
use crate::editor::workbench::project_browser;

fn assert_no_file_or_domain_effect(runtime: &mut crate::UiRuntime, command: &str) {
    assert!(click_menu(runtime, command).clipboard_commands.is_empty());
    assert!(wb(runtime).take_host_commands().is_empty());
    assert!(wb(runtime).read_state(|s| s.project_browser.clipboard.is_none()));
}
fn copy_result(runtime: &mut crate::UiRuntime) {
    open(runtime);
    assert!(!disabled(runtime, "copy"));
    assert!(
        click_menu(runtime, "edit/copy")
            .clipboard_commands
            .is_empty()
    );
    assert_eq!(
        wb(runtime).read_state(|s| s.project_browser.clipboard.clone()),
        Some(("a.md".into(), false))
    );
    assert!(wb(runtime).take_host_commands().is_empty());
}

#[test]
fn local_file_copy_without_app_session_projection_keeps_original_ui_contract() {
    let mut runtime = file_runtime(false);
    wb(&mut runtime).set_workspace_sessions(Vec::new(), String::new());
    render(&mut runtime);
    copy_result(&mut runtime);
}

#[test]
fn equal_directory_republication_revokes_old_menu_and_new_gesture_can_copy() {
    let mut runtime = file_runtime(false);
    open(&mut runtime);
    let page = wb(&mut runtime).read_state(|s| s.project_browser.pages[""].as_ref().clone());
    wb(&mut runtime).publish_project_directory(page);
    render(&mut runtime);
    assert_no_file_or_domain_effect(&mut runtime, "edit/copy");
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    copy_result(&mut runtime);
}

#[test]
fn hidden_or_same_key_reopened_file_tab_never_receives_old_menu_action() {
    for reopen in [false, true] {
        let mut runtime = file_runtime(false);
        open(&mut runtime);
        let original = wb(&mut runtime)
            .dock_layout
            .panel_for_tab("explorer")
            .unwrap();
        if reopen {
            let old = wb(&mut runtime)
                .dock_layout
                .take_tab_by_key("explorer")
                .unwrap()
                .instance_id();
            assert!(wb(&mut runtime).show_panel_raw("explorer"));
            let parent = wb(&mut runtime)
                .dock_layout
                .panel_for_tab("explorer")
                .unwrap();
            let new = wb(&mut runtime)
                .dock_layout
                .panel(&parent)
                .unwrap()
                .tabs
                .iter()
                .find(|tab| tab.key == "explorer")
                .unwrap()
                .instance_id();
            assert_ne!(old, new);
        } else {
            assert!(
                wb(&mut runtime)
                    .dock_layout
                    .set_panel_visible(&original, false)
            );
        }
        render(&mut runtime);
        assert_no_file_or_domain_effect(&mut runtime, "edit/undo");
    }
}

#[test]
fn changed_original_session_projection_revokes_file_top_source_even_same_title() {
    let mut runtime = file_runtime(false);
    open(&mut runtime);
    wb(&mut runtime).set_workspace_sessions(
        vec![EditorWorkspaceSessionTab {
            id: "42".into(),
            title: "同名项目".into(),
            modified: false,
        }],
        "42".into(),
    );
    render(&mut runtime);
    assert_no_file_or_domain_effect(&mut runtime, "edit/copy");
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    copy_result(&mut runtime);
}

#[test]
fn palette_keeps_frozen_original_file_after_other_real_browser_selects_another_entry() {
    let mut runtime = file_runtime(false);
    let other = wb(&mut runtime).detached_from(DockPanelTab::new("project", "资源"), 900., 640.);
    let mut other = crate::UiRuntime::new(other);
    palette(&mut runtime, "edit/copy");
    other.render(&mut UIRenderContext::new_headless(
        900,
        640,
        crate::Theme::light(),
    ));
    let rect = wb(&mut other)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "project")
        .unwrap()
        .1;
    let body =
        project_browser::rendering::body_rect(EditorWorkbench::dock_content_rect(rect), true);
    let tile = wb(&mut other).read_state(|s| {
        project_browser::grid::tiles(body, &s.project_browser)
            .into_iter()
            .find(|(entry, _)| entry.path == "b.md")
            .unwrap()
            .1
    });
    click(&mut other, Point::new(tile.x + 15., tile.y + 15.));
    assert_eq!(
        wb(&mut runtime)
            .read_state(|s| s.project_browser.selected.clone())
            .as_deref(),
        Some("b.md")
    );
    let result = runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
    assert!(result.clipboard_commands.is_empty());
    assert!(!wb(&mut runtime).command_palette.is_open());
    assert_eq!(
        wb(&mut runtime).read_state(|s| s.project_browser.clipboard.clone()),
        Some(("a.md".into(), false))
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn old_paste_prompt_and_inline_never_rebind_after_scope_projection_changes() {
    for inline in [false, true] {
        let mut runtime = file_runtime(false);
        let mut key = crate::KeyboardEvent::new(
            if inline {
                crate::KeyCode::N
            } else {
                crate::KeyCode::C
            },
            crate::KeyboardEventType::Down,
        );
        key.ctrl = true;
        runtime.dispatch_event(&UiEvent::Keyboard(key));
        if !inline {
            let mut paste =
                crate::KeyboardEvent::new(crate::KeyCode::V, crate::KeyboardEventType::Down);
            paste.ctrl = true;
            runtime.dispatch_event(&UiEvent::Keyboard(paste));
        }
        render(&mut runtime);
        if inline {
            runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("kept.md")));
        }
        wb(&mut runtime).set_workspace_sessions(
            vec![EditorWorkspaceSessionTab {
                id: "42".into(),
                title: "同名项目".into(),
                modified: false,
            }],
            "42".into(),
        );
        runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
        assert!(
            !wb(&mut runtime)
                .take_host_commands()
                .iter()
                .any(|command| matches!(
                    command.key.as_str(),
                    "project/files" | "project/inline_file"
                ))
        );
    }
}

#[test]
fn real_window_unfocused_cannot_revive_old_file_palette_source_after_input_refocus() {
    let mut runtime = file_runtime(false);
    palette(&mut runtime, "edit/copy");
    let input = runtime.focused().expect("原Palette Input必须真实聚焦");
    runtime.dispatch_event(&UiEvent::Window(crate::core::WindowEvent::Unfocused));
    assert_eq!(runtime.focused(), None);
    assert!(
        !wb(&mut runtime).command_palette.is_open(),
        "原Palette在真实窗口失焦时按既有Overlay合同关闭"
    );
    runtime.synchronize_native_focus(input, true);
    assert_eq!(
        runtime.focused(),
        None,
        "已关闭Palette的旧Input不得重新注册"
    );
    let result = runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
    assert!(result.clipboard_commands.is_empty());
    assert!(wb(&mut runtime).read_state(|state| state.project_browser.clipboard.is_none()));
    assert!(wb(&mut runtime).take_host_commands().is_empty());

    // 后来合法的原文件点击可以发起新手势；旧失焦不应永久禁用文件复制。
    for path in ["b.md", "a.md"] {
        let row = wb(&mut runtime)
            .read_state(|state| state.project_browser.explorer.row_rect_for_key(path))
            .expect("本窗原Explorer仍可见");
        click(
            &mut runtime,
            Point::new(row.x + 90., row.y + row.height * 0.5),
        );
    }
    assert_eq!(runtime.focused(), Some(wb(&mut runtime).component_id));
    palette(&mut runtime, "edit/copy");
    let result = runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
    assert!(result.clipboard_commands.is_empty());
    assert_eq!(
        wb(&mut runtime).read_state(|state| state.project_browser.clipboard.clone()),
        Some(("a.md".into(), false))
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
