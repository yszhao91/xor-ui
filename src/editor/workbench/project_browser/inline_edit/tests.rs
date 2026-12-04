//! 原UiRuntime中的行内命名、空名称/失焦取消和实际文件类型命令。
use super::*;
use crate::{TextEvent, UiRuntime};
#[path = "directory_tests.rs"]
mod directory;
#[path = "typed_tests.rs"]
mod typed;
fn wb(rt: &mut UiRuntime) -> &mut EditorWorkbench {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> (UiRuntime, UIRenderContext, Point) {
    let mut root = EditorWorkbench::new(1440.0, 900.0);
    root.enable_project_browser("命名测试");
    root.publish_project_directory(EditorProjectDirectoryPage {
        path: "".into(),
        offset: 0,
        total: 1,
        next_offset: None,
        entries: vec![EditorProjectEntry {
            path: "file.txt".into(),
            name: "file.txt".into(),
            directory: false,
            byte_len: 0,
        }],
    });
    root.update_transform(&Transform2D::identity());
    root.layout();
    let panel = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "explorer")
        .unwrap()
        .1;
    let body = super::super::rendering::body_rect(EditorWorkbench::dock_content_rect(panel), false);
    let point = Point::new(body.x + 90.0, body.y + 11.0);
    let mut rt = UiRuntime::new(root);
    let mut ctx = UIRenderContext::new_headless(1440, 900, crate::Theme::light());
    rt.render(&mut ctx);
    click(&mut rt, point);
    wb(&mut rt).take_host_commands();
    (rt, ctx, point)
}
fn click(rt: &mut UiRuntime, p: Point) {
    for e in [
        UiEvent::pointer_down(p),
        UiEvent::pointer_up(p),
        UiEvent::pointer_click(p),
    ] {
        rt.dispatch_event(&e);
    }
}
fn key(rt: &mut UiRuntime, key: KeyCode, ctrl: bool) {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = ctrl;
    rt.dispatch_event(&UiEvent::Keyboard(event));
}
#[test]
fn creates_arbitrary_extension_in_tree_and_rename_preserves_typed_extension() {
    let (mut rt, mut render, _) = fixture();
    key(&mut rt, KeyCode::N, true);
    rt.render(&mut render);
    assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.is_some()));
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("diagram.custom")));
    key(&mut rt, KeyCode::Enter, false);
    let commands = wb(&mut rt).take_host_commands();
    let request = commands
        .iter()
        .find(|c| c.key == "project/inline_file")
        .unwrap();
    let value: serde_json::Value =
        serde_json::from_str(request.payload.as_deref().unwrap()).unwrap();
    assert_eq!(value["path"], "diagram.custom");
    assert_eq!(value["create_new"], true);
    assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.as_ref().unwrap().submitted));
    wb(&mut rt).finish_project_inline(None);
    assert_eq!(
        wb(&mut rt).read_state(|s| s.project_browser.selected.clone()),
        Some("diagram.custom".into())
    );
    let (mut rt, mut render, _) = fixture();
    key(&mut rt, KeyCode::F2, false);
    rt.render(&mut render);
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("renamed.md")));
    key(&mut rt, KeyCode::Enter, false);
    let commands = wb(&mut rt).take_host_commands();
    let request = commands
        .iter()
        .find(|c| c.key == "project/inline_file")
        .unwrap();
    let value: serde_json::Value =
        serde_json::from_str(request.payload.as_deref().unwrap()).unwrap();
    assert_eq!(value["action"], "move");
    assert_eq!(value["path"], "file.txt");
    assert_eq!(value["destination"], "renamed.md");
    wb(&mut rt).finish_project_inline(Some("名称冲突".into()));
    rt.render(&mut render);
    assert_eq!(
        wb(&mut rt).read_state(|s| s
            .project_browser
            .inline
            .as_ref()
            .unwrap()
            .input
            .value()
            .to_owned()),
        "renamed.md"
    );
    wb(&mut rt).finish_project_inline(None);
    assert_eq!(
        wb(&mut rt).read_state(|s| s.project_browser.selected.clone()),
        Some("renamed.md".into())
    );
}
#[test]
fn empty_enter_escape_and_focus_loss_do_not_create_a_file_and_hover_tracks_actual_rows() {
    let (mut rt, mut render, p) = fixture();
    for cancel in [KeyCode::Enter, KeyCode::Escape] {
        key(&mut rt, KeyCode::N, true);
        rt.render(&mut render);
        key(&mut rt, cancel, false);
        assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.is_none()));
        assert!(
            !wb(&mut rt)
                .take_host_commands()
                .iter()
                .any(|c| c.key == "project/inline_file")
        );
        click(&mut rt, p);
    }
    key(&mut rt, KeyCode::N, true);
    rt.render(&mut render);
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("not-submitted.md")));
    click(&mut rt, Point::new(750.0, 400.0));
    assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.is_none()));
    assert!(
        !wb(&mut rt)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "project/inline_file")
    );
    rt.dispatch_event(&UiEvent::pointer_move(p));
    rt.render(&mut render);
    assert_eq!(
        wb(&mut rt).read_state(|s| s.project_browser.hovered.clone()),
        Some("file.txt".into())
    );
    assert_eq!(
        wb(&mut rt).read_state(|s| s
            .project_browser
            .explorer
            .hovered_row_key()
            .map(str::to_owned)),
        Some("file.txt".into())
    );
    rt.dispatch_event(&UiEvent::pointer_move(Point::new(750.0, 400.0)));
    rt.render(&mut render);
    assert!(wb(&mut rt).read_state(|s| s.project_browser.explorer.hovered_row_key().is_none()));
}

#[test]
fn async_creation_returns_focus_to_tree_and_f2_never_falls_into_object_prompt() {
    let (mut rt, mut render, _) = fixture();
    key(&mut rt, KeyCode::N, true);
    rt.render(&mut render);
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("new.md")));
    key(&mut rt, KeyCode::Enter, false);
    wb(&mut rt).finish_project_inline(None);
    wb(&mut rt).publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: 1,
        next_offset: None,
        entries: vec![EditorProjectEntry {
            path: "new.md".into(),
            name: "new.md".into(),
            directory: false,
            byte_len: 0,
        }],
    });
    wb(&mut rt).open_text_document("new.md", String::new());
    rt.render(&mut render);
    key(&mut rt, KeyCode::F2, false);
    assert!(!wb(&mut rt).prompt_dialog.is_open(), "不得打开对象改名弹窗");
    assert_eq!(
        wb(&mut rt).read_state(|s| s
            .project_browser
            .inline
            .as_ref()
            .map(|e| e.input.value().to_owned())),
        Some("new.md".into())
    );
    key(&mut rt, KeyCode::Escape, false);
    click(&mut rt, Point::new(750.0, 400.0));
    key(&mut rt, KeyCode::F2, false);
    assert!(
        !wb(&mut rt).prompt_dialog.is_open(),
        "无场景文档不能触发对象改名"
    );
}

#[path = "shortcut_focus_tests.rs"]
mod shortcut_focus;
