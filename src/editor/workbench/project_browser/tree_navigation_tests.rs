//! 通过原UiRuntime/Tree的真实按键验证分支导航；不使用另一份可见行算法。
use super::*;
use crate::{Theme, UIRenderContext, UiRuntime};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn entry(path: &str, directory: bool) -> EditorProjectEntry {
    EditorProjectEntry {
        path: path.into(),
        name: path.rsplit('/').next().unwrap().into(),
        directory,
        byte_len: 0,
    }
}
fn page(path: &str, entries: Vec<EditorProjectEntry>) -> EditorProjectDirectoryPage {
    EditorProjectDirectoryPage {
        path: path.into(),
        offset: 0,
        total: entries.len(),
        next_offset: None,
        entries,
    }
}
fn fixture(loaded: bool) -> (UiRuntime, UIRenderContext) {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.enable_project_browser("分支导航");
    workbench.publish_project_directory(page(
        "",
        vec![entry("Assets", true), entry("root.txt", false)],
    ));
    if loaded {
        workbench.publish_project_directory(page(
            "Assets",
            vec![entry("Assets/Models", true), entry("Assets/a.txt", false)],
        ));
        workbench.publish_project_directory(page(
            "Assets/Models",
            vec![entry("Assets/Models/part.xm", false)],
        ));
    }
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1440, 900, Theme::light());
    runtime.render(&mut render);
    let row = root(&mut runtime)
        .read_state(|s| s.project_browser.explorer.row_rect_for_key("Assets"))
        .unwrap();
    let point = Point::new(row.x + 90.0, row.y + row.height * 0.5);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    root(&mut runtime).take_host_commands();
    (runtime, render)
}
fn press(runtime: &mut UiRuntime, render: &mut UIRenderContext, key: KeyCode, selected: &str) {
    runtime.dispatch_event(&UiEvent::key_down(key));
    runtime.render(render);
    root(runtime).read_state(|s| {
        assert_eq!(s.project_browser.selected.as_deref(), Some(selected));
        assert_eq!(s.project_browser.explorer.selected_key(), Some(selected));
        assert!(
            s.project_browser
                .explorer
                .row_rect_for_key(selected)
                .is_some()
        );
    });
}

#[test]
fn right_expands_then_enters_first_child_and_left_collapses_then_returns_to_parent() {
    let (mut runtime, mut render) = fixture(true);
    for (key, expected) in [
        (KeyCode::Right, "Assets"),
        (KeyCode::Right, "Assets/Models"),
        (KeyCode::Right, "Assets/Models"),
        (KeyCode::Right, "Assets/Models/part.xm"),
        (KeyCode::Right, "Assets/Models/part.xm"),
        (KeyCode::Left, "Assets/Models"),
        (KeyCode::Left, "Assets/Models"),
        (KeyCode::Left, "Assets"),
        (KeyCode::Left, "Assets"),
        (KeyCode::Left, "Assets"),
    ] {
        press(&mut runtime, &mut render, key, expected);
    }
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert!(
        root(&mut runtime).read_state(|s| s
            .project_browser
            .explorer
            .get_expanded_keys()
            .is_empty())
    );
}

#[test]
fn right_on_pending_or_empty_directory_never_selects_synthetic_rows_or_opens_a_document() {
    let (mut runtime, mut render) = fixture(false);
    press(&mut runtime, &mut render, KeyCode::Right, "Assets");
    press(&mut runtime, &mut render, KeyCode::Right, "Assets");
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "project/directory");
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["path"], "Assets");
    root(&mut runtime)
        .publish_project_directory(page("Assets", vec![entry("Assets/a.txt", false)]));
    runtime.render(&mut render);
    press(&mut runtime, &mut render, KeyCode::Right, "Assets/a.txt");
    press(&mut runtime, &mut render, KeyCode::Left, "Assets");
    press(&mut runtime, &mut render, KeyCode::Left, "Assets");
    root(&mut runtime).publish_project_directory(page("Assets", Vec::new()));
    runtime.render(&mut render);
    press(&mut runtime, &mut render, KeyCode::Right, "Assets");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn returning_to_parent_reveals_original_tree_row_after_keyboard_scroll() {
    let (mut runtime, mut render) = fixture(false);
    let entries = (0..128)
        .map(|i| entry(&format!("Assets/file{i:03}.txt"), false))
        .collect();
    root(&mut runtime).publish_project_directory(page("Assets", entries));
    runtime.render(&mut render);
    press(&mut runtime, &mut render, KeyCode::Right, "Assets");
    press(
        &mut runtime,
        &mut render,
        KeyCode::Right,
        "Assets/file000.txt",
    );
    for i in 1..128 {
        press(
            &mut runtime,
            &mut render,
            KeyCode::Down,
            &format!("Assets/file{i:03}.txt"),
        );
    }
    assert!(root(&mut runtime).read_state(|s| s.project_browser.explorer.current_scroll_row() > 0));
    press(&mut runtime, &mut render, KeyCode::Left, "Assets");
    assert_eq!(
        root(&mut runtime).read_state(|s| s.project_browser.explorer.current_scroll_row()),
        0
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
