//! 文件命名不能抢菜单 Enter，也不能在打开全局菜单时取消原行内会话。
use super::*;
use crate::{Theme, UiRuntime};
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn menus() -> Vec<MenuItem> {
    vec![MenuItem::new("edit", "编辑").children(vec![
        MenuItem::new("undo", "撤销"),
        MenuItem::new("copy", "复制"),
    ])]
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
#[test]
fn global_menu_keyboard_undo_preserves_inline_file_and_never_creates_it() {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(menus),
        ..Default::default()
    };
    let mut root = EditorWorkbench::new_with_profile(1440., 900., profile);
    root.enable_project_browser("inline-menu");
    root.publish_project_directory(EditorProjectDirectoryPage {
        path: "".into(),
        offset: 0,
        total: 1,
        next_offset: None,
        entries: vec![EditorProjectEntry {
            path: "existing.txt".into(),
            name: "existing.txt".into(),
            directory: false,
            byte_len: 0,
        }],
    });
    let mut runtime = UiRuntime::new(root);
    let mut ctx = UIRenderContext::new_headless(1440, 900, Theme::light());
    runtime.render(&mut ctx);
    let (_, panel) = wb(&mut runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "explorer")
        .unwrap();
    let body =
        project_browser::rendering::body_rect(EditorWorkbench::dock_content_rect(panel), false);
    click(&mut runtime, Point::new(body.x + 90., body.y + 11.));
    let mut new = KeyboardEvent::new(KeyCode::N, KeyboardEventType::Down);
    new.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(new));
    runtime.render(&mut ctx);
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.inline.is_some()));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("notes.md")));
    let focus = runtime.focused();
    let rect = wb(&mut runtime).menu_command_rect("edit").unwrap();
    click(
        &mut runtime,
        Point::new(rect.x + 12., rect.y + rect.height * 0.5),
    );
    assert_eq!(runtime.focused(), focus);
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.inline.is_some()));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(!wb(&mut runtime).visible_menu_open());
    assert_eq!(
        wb(&mut runtime).read_state(|s| s
            .project_browser
            .inline
            .as_ref()
            .unwrap()
            .input
            .value()
            .to_string()),
        ""
    );
    assert!(
        wb(&mut runtime)
            .take_host_commands()
            .iter()
            .all(|c| c.key != "project/inline_file")
    );
}
