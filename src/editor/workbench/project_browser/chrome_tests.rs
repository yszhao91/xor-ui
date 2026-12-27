use super::*;
use crate::UiRuntime;

fn workbench() -> EditorWorkbench {
    let mut view = EditorWorkbench::new(1200.0, 800.0);
    view.enable_project_browser("XOR");
    view.publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: 1,
        next_offset: None,
        entries: vec![EditorProjectEntry {
            path: "src".into(),
            name: "src".into(),
            directory: true,
            byte_len: 0,
        }],
    });
    view.update_transform(&Transform2D::identity());
    view
}
fn panel(view: &EditorWorkbench) -> Rect {
    EditorWorkbench::dock_content_rect(
        view.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(id, _)| id == "explorer")
            .unwrap()
            .1,
    )
}
fn click(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn collapsed_root_moves_all_other_view_headers_up_without_negative_geometry() {
    let mut chrome = chrome::ExplorerChrome::default();
    let rect = Rect::new(0., 0., 280., 600.);
    let expanded = chrome::sections(rect, &chrome);
    assert_eq!(expanded[2].0.bottom(), rect.bottom());
    chrome.root_collapsed = true;
    let collapsed = chrome::sections(rect, &chrome);
    assert_eq!(collapsed[0].1.height, 0.);
    assert_eq!(collapsed[1].0.y, 22.);
    assert_eq!(collapsed[2].0.y, 44.);
    for size in [0., 8., 30., 60.] {
        for (header, body) in chrome::sections(Rect::new(0., 0., 48., size), &chrome) {
            assert!(header.height >= 0. && body.height >= 0. && body.bottom() <= size);
        }
    }
}
#[test]
fn root_header_collapses_once_per_real_gesture_and_keeps_tree_selection() {
    let view = workbench();
    let rect = panel(&view);
    let mut runtime = UiRuntime::new(view);
    click(&mut runtime, Point::new(rect.x + 40., rect.y + 11.));
    assert!(root(&mut runtime).read_state(|s| s.project_browser.chrome.root_collapsed));
    click(&mut runtime, Point::new(rect.x + 40., rect.y + 11.));
    assert!(!root(&mut runtime).read_state(|s| s.project_browser.chrome.root_collapsed));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
#[test]
fn hover_new_file_uses_original_inline_input_and_folders_collapse_without_data_loss() {
    let view = workbench();
    let rect = panel(&view);
    let actions = chrome::actions(chrome::sections(rect, &chrome::ExplorerChrome::default())[0].0);
    for (_, _, icon, _) in &actions {
        assert!(crate::icon_key_exists(&format!("codicon:{icon}")));
    }
    let new_file = actions
        .iter()
        .find(|(_, key, _, _)| *key == "project/new_file")
        .unwrap()
        .0;
    let p = Point::new(new_file.x + 11., new_file.y + 11.);
    let mut runtime = UiRuntime::new(view);
    runtime.dispatch_event(&UiEvent::pointer_move(p));
    assert_eq!(
        root(&mut runtime).read_state(|s| s.project_browser.chrome.hovered),
        Some(chrome::ChromeHit::Action("project/new_file"))
    );
    click(&mut runtime, p);
    assert!(root(&mut runtime).read_state(|s| {
        s.project_browser
            .inline
            .as_ref()
            .is_some_and(|e| e.action == "project/new_file")
    }));
    assert!(
        root(&mut runtime).take_host_commands().is_empty(),
        "命名未确认不能写磁盘"
    );
}
#[test]
fn contributed_views_fold_independently_and_refresh_targets_existing_directory_owner() {
    let mut view = workbench();
    view.publish_explorer_view("outline", "Outline", vec!["actual symbol".into()]);
    let rect = panel(&view);
    let sections = view.read_state(|s| chrome::sections(rect, &s.project_browser.chrome));
    let mut runtime = UiRuntime::new(view);
    click(
        &mut runtime,
        Point::new(rect.x + 40., sections[1].0.y + 11.),
    );
    assert!(!root(&mut runtime).read_state(|s| s.project_browser.chrome.views[0].collapsed));
    assert!(root(&mut runtime).read_state(|s| s.project_browser.chrome.views[1].collapsed));
    let refresh = chrome::actions(sections[0].0)
        .into_iter()
        .find(|(_, k, _, _)| *k == "project/refresh")
        .unwrap()
        .0;
    click(&mut runtime, Point::new(refresh.x + 11., refresh.y + 11.));
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "project/directory");
}

#[test]
fn keyboard_menu_clears_explorer_tooltip_and_pointer_can_restore_it() {
    let mut view = workbench();
    view.profile.menu_factory =
        Some(|| vec![MenuItem::new("file", "文件").children(vec![MenuItem::new("open", "打开")])]);
    let rect = panel(&view);
    let bounds =
        chrome::actions(chrome::sections(rect, &chrome::ExplorerChrome::default())[0].0)[0].0;
    let point = Point::new(bounds.x + 11.0, bounds.y + 11.0);
    let mut runtime = UiRuntime::new(view);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert!(root(&mut runtime).read_state(|s| s.project_browser.chrome.hovered.is_some()));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F10));
    assert!(root(&mut runtime).visible_menu_open());
    assert!(root(&mut runtime).read_state(|s| s.project_browser.chrome.hovered.is_none()));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert!(root(&mut runtime).read_state(|s| s.project_browser.chrome.hovered.is_some()));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[path = "chrome_tests/creation_cancel.rs"]
mod creation_cancel;

// 仅测试编译。像素回归与交互回归共用工作台布局，禁止在渲染层重建另一棵 Dock。
impl EditorWorkbench {
    /// 从已布局的真实面板返回根标题及新建文件操作的点击位置，单位 DIP。
    pub(crate) fn explorer_capture_targets(&self) -> (Point, Point) {
        let content = panel(self);
        let header = self.read_state(|s| chrome::sections(content, &s.project_browser.chrome)[0].0);
        let create = chrome::actions(header)
            .into_iter()
            .find(|(_, key, _, _)| *key == "project/new_file")
            .expect("需要新建文件操作")
            .0;
        (
            Point::new(header.x + 40., header.y + header.height * 0.5),
            Point::new(
                create.x + create.width * 0.5,
                create.y + create.height * 0.5,
            ),
        )
    }

    pub(crate) fn explorer_new_file_hovered(&self) -> bool {
        self.read_state(|s| {
            s.project_browser.chrome.hovered == Some(chrome::ChromeHit::Action("project/new_file"))
        })
    }

    pub(crate) fn explorer_root_collapsed(&self) -> bool {
        self.read_state(|s| s.project_browser.chrome.root_collapsed)
    }

    pub(crate) fn explorer_creating_file(&self) -> bool {
        self.read_state(|s| {
            s.project_browser
                .inline
                .as_ref()
                .is_some_and(|e| e.action == "project/new_file")
        })
    }
}
