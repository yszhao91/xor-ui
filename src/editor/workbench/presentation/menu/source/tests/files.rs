//! 原Tree/资源页的菜单来源Before；禁用动作只报可用性缺口，不伪造点击结果。
use super::*;
use crate::editor::workbench::project_browser;
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, Point, UiEvent, UiRuntime};

pub(super) fn file_runtime(resources: bool) -> UiRuntime {
    let mut runtime = root(profile());
    // 仍走原App使用的公开会话投影setter，不伪造FileState或新来源API。
    wb(&mut runtime).set_workspace_sessions(
        vec![EditorWorkspaceSessionTab {
            id: "41".into(),
            title: "同名项目".into(),
            modified: false,
        }],
        "41".into(),
    );
    wb(&mut runtime).enable_project_browser("同名项目");
    wb(&mut runtime).publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: 2,
        next_offset: None,
        entries: ["a.md", "b.md"]
            .map(|path| EditorProjectEntry {
                path: path.into(),
                name: path.into(),
                directory: false,
                byte_len: 1,
            })
            .to_vec(),
    });
    if resources {
        wb(&mut runtime).open_resource_browser("");
    }
    // 与App的原MenuAvailability合同相同：文字复制默认无作者，领域历史可用。
    // 此处只通过原公开host投影API，不伪造FileState或实际场景作者结果。
    wb(&mut runtime).set_menu_item_states(
        ["undo", "redo", "copy"]
            .map(|key| EditorMenuItemState {
                command: format!("edit/{key}"),
                disabled: key == "copy",
                checked: false,
            })
            .to_vec(),
    );
    render(&mut runtime);
    let surface = if resources { "project" } else { "explorer" };
    assert!(
        wb(&mut runtime)
            .visible_panel_keys()
            .iter()
            .any(|key| key == surface),
        "坐标必须来自本窗实际可见的原文件表面"
    );
    let point = if resources {
        let rect = wb(&mut runtime)
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == "project")
            .unwrap()
            .1;
        let body =
            project_browser::rendering::body_rect(EditorWorkbench::dock_content_rect(rect), true);
        let tile = wb(&mut runtime).read_state(|s| {
            project_browser::grid::tiles(body, &s.project_browser)
                .into_iter()
                .find(|(entry, _)| entry.path == "a.md")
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
    let source = wb(&mut runtime).component_id;
    assert_eq!(runtime.focused(), Some(source), "必须真实聚焦所点文件表面");
    assert_eq!(
        wb(&mut runtime)
            .read_state(|s| s.project_browser.selected.clone())
            .as_deref(),
        Some("a.md")
    );
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.clipboard.is_none()));
    wb(&mut runtime).take_host_commands();
    runtime
}
pub(super) fn palette(runtime: &mut UiRuntime, command: &str) {
    let mut key = KeyboardEvent::new(KeyCode::P, KeyboardEventType::Down);
    key.ctrl = true;
    key.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
    assert!(
        wb(runtime).command_palette.is_open(),
        "原CtrlShiftP必须打开真实Palette"
    );
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new(command)));
    assert_eq!(wb(runtime).command_palette.query(), command);
}
#[test]
fn selected_file_top_copy_is_available_and_uses_original_file_clipboard() {
    for resources in [false, true] {
        let mut runtime = file_runtime(resources);
        open(&mut runtime);
        assert!(
            !disabled(&mut runtime, "copy"),
            "真实文件已选中，顶部Copy仍禁用是可用性缺口"
        );
        let result = click_menu(&mut runtime, "edit/copy");
        assert!(
            result.clipboard_commands.is_empty(),
            "文件不能写进OS文字剪贴板"
        );
        assert_eq!(
            wb(&mut runtime).read_state(|s| s.project_browser.clipboard.clone()),
            Some(("a.md".into(), false))
        );
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}
#[test]
fn selected_file_palette_copy_is_actionable_and_uses_original_file_clipboard() {
    for resources in [false, true] {
        let mut runtime = file_runtime(resources);
        palette(&mut runtime, "edit/copy");
        let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        assert!(
            !wb(&mut runtime).command_palette.is_open(),
            "原菜单投影的文件Copy不能保持disabled"
        );
        assert!(result.clipboard_commands.is_empty());
        assert_eq!(
            wb(&mut runtime).read_state(|s| s.project_browser.clipboard.clone()),
            Some(("a.md".into(), false))
        );
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}
#[test]
fn file_top_history_never_dispatches_enabled_domain_undo_or_redo() {
    for resources in [false, true] {
        for key in ["undo", "redo"] {
            let mut runtime = file_runtime(resources);
            open(&mut runtime);
            assert!(
                click_menu(&mut runtime, &format!("edit/{key}"))
                    .clipboard_commands
                    .is_empty()
            );
            assert!(
                wb(&mut runtime).take_host_commands().is_empty(),
                "文件历史不可借领域Undo/Redo执行"
            );
            assert!(wb(&mut runtime).read_state(|s| s.project_browser.clipboard.is_none()));
        }
    }
}
#[test]
fn old_file_menu_intention_cannot_fall_back_to_domain_after_real_source_blur() {
    for resources in [false, true] {
        for key in ["undo", "redo"] {
            let mut runtime = file_runtime(resources);
            let original = runtime.focused().unwrap();
            open(&mut runtime);
            assert_eq!(
                runtime.focused(),
                Some(original),
                "顶部菜单原手势保持源FM焦点"
            );
            runtime.synchronize_native_focus(original, false);
            assert_eq!(
                runtime.focused(),
                None,
                "原Native focus入口必须真实送达源Blur"
            );
            assert!(
                wb(&mut runtime).visible_menu_open(),
                "只撤销焦点，不假装菜单已关"
            );
            let result = click_menu(&mut runtime, &format!("edit/{key}"));
            assert!(result.clipboard_commands.is_empty());
            assert!(
                wb(&mut runtime).take_host_commands().is_empty(),
                "旧File菜单失去来源后不能转给领域作者"
            );
        }
    }
}
#[test]
fn native_text_copy_still_uses_original_author_and_os_text_clipboard() {
    let mut runtime = native();
    let original = runtime.focused();
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    open(&mut runtime);
    assert!(!disabled(&mut runtime, "copy"));
    assert_eq!(
        click_menu(&mut runtime, "edit/copy").clipboard_commands,
        vec![crate::ClipboardCommand::Write("原文档🧩".into())]
    );
    assert_eq!(runtime.focused(), original);
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.clipboard.is_none()));
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
#[test]
fn domain_without_file_source_keeps_original_enabled_history_commands() {
    let mut runtime = root(profile());
    assert!(!wb(&mut runtime).read_state(|s| s.project_browser.enabled));
    wb(&mut runtime).set_menu_item_states(
        ["undo", "redo"]
            .map(|key| EditorMenuItemState {
                command: format!("edit/{key}"),
                disabled: false,
                checked: false,
            })
            .to_vec(),
    );
    for key in ["undo", "redo"] {
        open(&mut runtime);
        assert!(!disabled(&mut runtime, key));
        assert!(
            click_menu(&mut runtime, &format!("edit/{key}"))
                .clipboard_commands
                .is_empty()
        );
        let commands = wb(&mut runtime).take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, format!("edit/{key}"));
    }
}
