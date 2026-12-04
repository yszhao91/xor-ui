//! 原Runtime验证文件快捷键准入与旧菜单重验；不伪造文字能力或回收作者。
use super::*;
use crate::core::{EditCommand, PointerButton, PointerPhase};
use crate::{ContextMenuItem, Theme, UiRuntime};

const SHORTCUTS: [EditorCommandShortcut; 3] = [
    EditorCommandShortcut::command(KeyCode::Z, false, "edit/undo"),
    EditorCommandShortcut::command(KeyCode::Z, true, "edit/redo"),
    EditorCommandShortcut::command(KeyCode::Y, false, "edit/redo"),
];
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
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
fn fixture(resources: bool) -> (UiRuntime, Point) {
    let mut w = EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            interaction: EditorWorkbenchInteractionProfile {
                shortcuts: &SHORTCUTS,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    w.enable_project_browser("文件快捷键准入");
    w.publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: 1,
        next_offset: None,
        entries: vec![EditorProjectEntry {
            path: "a.md".into(),
            name: "a.md".into(),
            directory: false,
            byte_len: 1,
        }],
    });
    if resources {
        w.open_resource_browser("");
    }
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    let point = if resources {
        let panel = wb(&mut runtime)
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == "project")
            .unwrap()
            .1;
        let body = rendering::body_rect(EditorWorkbench::dock_content_rect(panel), true);
        let tile = wb(&mut runtime).read_state(|s| {
            grid::tiles(body, &s.project_browser)
                .into_iter()
                .next()
                .unwrap()
                .1
        });
        Point::new(tile.x + 15., tile.y + 15.)
    } else {
        let row = wb(&mut runtime)
            .read_state(|s| s.project_browser.explorer.row_rect_for_key("a.md"))
            .unwrap();
        Point::new(row.x + 90., row.y + row.height * 0.5)
    };
    click(&mut runtime, point);
    let id = wb(&mut runtime).component_id;
    assert_eq!(
        runtime.focused(),
        Some(id),
        "真实文件表面必须持有原Runtime焦点"
    );
    assert_eq!(
        wb(&mut runtime)
            .read_state(|s| s.project_browser.selected.clone())
            .as_deref(),
        Some("a.md")
    );
    wb(&mut runtime).take_host_commands();
    (runtime, point)
}
fn availability(runtime: &mut UiRuntime, restore: Option<bool>) {
    let mut states = vec![EditorMenuItemState {
        command: "edit/redo".into(),
        disabled: false,
        checked: false,
    }];
    if let Some(enabled) = restore {
        states.push(EditorMenuItemState {
            command: "project/restore".into(),
            disabled: !enabled,
            checked: false,
        });
    }
    wb(runtime).set_menu_item_states(states);
}
fn press(runtime: &mut UiRuntime, key: KeyCode, shift: bool, meta: bool) {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = !meta;
    event.meta = meta;
    event.shift = shift;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
}
fn commands(runtime: &mut UiRuntime) -> Vec<String> {
    wb(runtime)
        .take_host_commands()
        .into_iter()
        .map(|c| c.key)
        .collect()
}
fn restore_item(runtime: &mut UiRuntime) -> ContextMenuItem {
    context_menu::items(wb(runtime))
        .into_iter()
        .find(|i| i.key == "project/restore")
        .unwrap()
}
fn open_restore(runtime: &mut UiRuntime, point: Point) {
    for phase in [PointerPhase::Down, PointerPhase::Up, PointerPhase::Click] {
        runtime.dispatch_event(&UiEvent::pointer(point, PointerButton::Right, phase));
    }
    render(runtime);
    assert!(wb(runtime).context_menu.is_open(), "必须打开原文件菜单");
    assert!(
        !wb(runtime)
            .context_menu
            .items
            .iter()
            .find(|i| i.key == "project/restore")
            .unwrap()
            .disabled
    );
    // 原菜单末项是刷新，前一可用项是恢复；经真实键盘选择，不直接设置clicked_key。
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Up));
}
#[test]
fn file_ctrl_shift_z_never_restores_or_reaches_domain_redo() {
    for resources in [false, true] {
        for meta in [false, true] {
            let (mut runtime, _) = fixture(resources);
            availability(&mut runtime, Some(true));
            press(&mut runtime, KeyCode::Z, true, meta);
            assert!(
                commands(&mut runtime).is_empty(),
                "文件CtrlShiftZ不能恢复删除或改领域历史"
            );
        }
    }
}
#[test]
fn file_ctrl_y_never_reaches_domain_redo() {
    for resources in [false, true] {
        for meta in [false, true] {
            let (mut runtime, _) = fixture(resources);
            availability(&mut runtime, Some(true));
            press(&mut runtime, KeyCode::Y, false, meta);
            assert!(
                commands(&mut runtime).is_empty(),
                "文件CtrlY未实现，不能回退领域Redo"
            );
        }
    }
}
#[test]
fn unavailable_or_unknown_restore_has_identical_keyboard_and_menu_qualification() {
    for enabled in [None, Some(false)] {
        for resources in [false, true] {
            let (mut runtime, _) = fixture(resources);
            availability(&mut runtime, enabled);
            press(&mut runtime, KeyCode::Z, false, false);
            assert!(
                commands(&mut runtime).is_empty(),
                "无宿主恢复事实不能发送请求"
            );
            assert!(restore_item(&mut runtime).disabled);
        }
    }
}
#[test]
fn enabled_restore_keyboard_and_menu_each_emit_one_original_request() {
    for resources in [false, true] {
        let (mut runtime, point) = fixture(resources);
        availability(&mut runtime, Some(true));
        assert!(!restore_item(&mut runtime).disabled);
        press(&mut runtime, KeyCode::Z, false, false);
        assert_eq!(commands(&mut runtime), vec!["project/restore"]);
        open_restore(&mut runtime, point);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        assert_eq!(commands(&mut runtime), vec!["project/restore"]);
    }
}
#[test]
fn opened_restore_menu_rechecks_host_before_enter_instead_of_domain_fallback() {
    for enabled in [None, Some(false)] {
        for resources in [false, true] {
            let (mut runtime, point) = fixture(resources);
            availability(&mut runtime, Some(true));
            open_restore(&mut runtime, point);
            availability(&mut runtime, enabled);
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
            assert!(!wb(&mut runtime).context_menu.is_open());
            assert!(
                commands(&mut runtime).is_empty(),
                "旧菜单不得绕过当前恢复资格"
            );
        }
    }
}
#[test]
fn native_text_redo_keeps_its_original_input_and_history_with_browser_enabled() {
    for (key, shift) in [(KeyCode::Y, false), (KeyCode::Z, true)] {
        let (mut runtime, _) = fixture(false);
        wb(&mut runtime).open_text_document("a.md", "原文档🧩".into());
        render(&mut runtime);
        let input = wb(&mut runtime)
            .text_document_surface_identity("a.md")
            .unwrap();
        runtime.synchronize_native_focus(input, true);
        assert_eq!(runtime.focused(), Some(input));
        runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("编辑")));
        let edited = wb(&mut runtime).text_document_snapshot("a.md").unwrap().0;
        assert_ne!(edited, "原文档🧩");
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
        assert_eq!(
            wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
            "原文档🧩"
        );
        press(&mut runtime, key, shift, false);
        assert_eq!(
            wb(&mut runtime).text_document_snapshot("a.md").unwrap().0,
            edited
        );
        assert_eq!(
            wb(&mut runtime).text_document_surface_identity("a.md"),
            Some(input)
        );
        assert!(commands(&mut runtime).is_empty());
    }
}

#[path = "shortcut_qualification_tests/delete_repeat.rs"]
mod delete_repeat;
