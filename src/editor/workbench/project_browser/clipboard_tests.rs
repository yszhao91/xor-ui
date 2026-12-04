//! 原文件剪贴板回执与两Runtime的命名确认；不调用第二剪贴板执行器。
use super::*;
use crate::UiRuntime;

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.enable_project_browser("文件剪贴板");
    workbench.publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: 2,
        next_offset: None,
        entries: ["a.md", "b.md"]
            .map(|path| EditorProjectEntry {
                path: path.into(),
                name: path.into(),
                directory: false,
                byte_len: 0,
            })
            .to_vec(),
    });
    workbench
}
fn render(runtime: &mut UiRuntime, width: u32, height: u32) {
    runtime.render(&mut UIRenderContext::new_headless(
        width,
        height,
        crate::Theme::light(),
    ));
}
fn shortcut(runtime: &mut UiRuntime, key: KeyCode) {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
}
fn click(runtime: &mut UiRuntime, rect: Rect) {
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
#[test]
fn successful_move_or_delete_coordinates_only_the_affected_original_file_clipboard() {
    for cut in [false, true] {
        let workbench = fixture();
        workbench.with_state(|s| s.project_browser.clipboard = Some(("Assets/a.md".into(), cut)));
        workbench.project_file_path_changed("Assets2", Some("Other"));
        assert_eq!(
            workbench.read_state(|s| s.project_browser.clipboard.clone()),
            Some(("Assets/a.md".into(), cut))
        );
        workbench.project_file_path_changed("Assets", Some("Models"));
        assert_eq!(
            workbench.read_state(|s| s.project_browser.clipboard.clone()),
            (!cut).then_some(("Models/a.md".into(), false))
        );
        workbench.with_state(|s| s.project_browser.clipboard = Some(("Models/a.md".into(), cut)));
        workbench.project_file_path_changed("Models", None);
        assert!(workbench.read_state(|s| s.project_browser.clipboard.is_none()));
        assert!(
            context_menu::items(&workbench)
                .iter()
                .find(|item| item.key == "project/paste")
                .unwrap()
                .disabled
        );
    }
}
#[test]
fn paste_prompt_keeps_original_source_and_cut_after_other_browser_runtime_changes_clipboard() {
    for cut in [false, true] {
        let workbench = fixture();
        let resource =
            workbench.detached_from(DockPanelTab::new("project", "资源管理"), 900.0, 640.0);
        let mut source = UiRuntime::new(workbench);
        let mut other = UiRuntime::new(resource);
        render(&mut source, 1440, 900);
        render(&mut other, 900, 640);
        let row = wb(&mut source)
            .read_state(|s| s.project_browser.explorer.row_rect_for_key("a.md"))
            .unwrap();
        click(&mut source, row);
        shortcut(&mut source, if cut { KeyCode::X } else { KeyCode::C });
        shortcut(&mut source, KeyCode::V);
        render(&mut source, 1440, 900);
        // 在第二个真实资源页形成选择和Ctrl+X/C；第一个Prompt仍持原输入与确认资格。
        let panel = wb(&mut other)
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == "project")
            .unwrap()
            .1;
        let body = rendering::body_rect(EditorWorkbench::dock_content_rect(panel), true);
        let tile = wb(&mut other).read_state(|s| {
            grid::tiles(body, &s.project_browser)
                .into_iter()
                .find(|(entry, _)| entry.path == "b.md")
                .unwrap()
                .1
        });
        click(&mut other, tile);
        shortcut(&mut other, if cut { KeyCode::C } else { KeyCode::X });
        assert_eq!(
            wb(&mut source).read_state(|s| s.project_browser.clipboard.clone()),
            Some(("b.md".into(), !cut))
        );
        source.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        let command = wb(&mut source)
            .take_host_commands()
            .into_iter()
            .find(|command| command.key == "project/files")
            .expect("原命名确认应只产生一次文件Operation");
        let request: serde_json::Value =
            serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
        assert_eq!(request["path"], "a.md");
        assert_eq!(request["action"], if cut { "move" } else { "copy" });
        assert_ne!(request["destination"], "a.md");
        assert_eq!(
            wb(&mut source).read_state(|s| s.project_browser.clipboard.clone()),
            Some(("b.md".into(), !cut))
        );
    }
}
