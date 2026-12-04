//! 目录F2必须在原父目录改名；原Input取消和冲突仍不得提交文件动作。
use super::*;

fn directory_fixture(source: &str) -> (UiRuntime, UIRenderContext, Point) {
    let mut root = EditorWorkbench::new(1440.0, 900.0);
    root.enable_project_browser("目录改名");
    let entry = |path: &str| EditorProjectEntry {
        path: path.into(),
        name: path.rsplit('/').next().unwrap().into(),
        directory: true,
        byte_len: 0,
    };
    let page = |path: &str, entries: Vec<EditorProjectEntry>| EditorProjectDirectoryPage {
        path: path.into(),
        offset: 0,
        total: entries.len(),
        next_offset: None,
        entries,
    };
    root.publish_project_directory(page("", vec![entry("Assets"), entry("Other")]));
    if source.contains('/') {
        root.publish_project_directory(page("Assets", vec![entry(source)]));
        root.with_state(|s| {
            s.project_browser.explorer.set_expanded_keys(["Assets"]);
            s.project_browser.rebuild();
        });
    }
    root.update_transform(&Transform2D::identity());
    root.layout();
    let mut runtime = UiRuntime::new(root);
    let mut render = UIRenderContext::new_headless(1440, 900, crate::Theme::light());
    runtime.render(&mut render);
    let row = wb(&mut runtime)
        .read_state(|s| s.project_browser.explorer.row_rect_for_key(source))
        .expect("按实际可见行命中目录");
    let point = Point::new(row.x + 90.0, row.y + row.height * 0.5);
    click(&mut runtime, point);
    wb(&mut runtime).take_host_commands();
    (runtime, render, point)
}

#[test]
fn f2_directory_rename_uses_original_parent_instead_of_moving_into_itself() {
    for (source, expected) in [
        ("Assets", "重命名.custom"),
        ("Assets/Models", "Assets/重命名.custom"),
    ] {
        let (mut runtime, mut render, _) = directory_fixture(source);
        key(&mut runtime, KeyCode::F2, false);
        runtime.render(&mut render);
        runtime.dispatch_event(&UiEvent::Text(TextEvent::new("重命名.custom")));
        key(&mut runtime, KeyCode::Enter, false);
        let request = wb(&mut runtime)
            .take_host_commands()
            .into_iter()
            .find(|c| c.key == "project/inline_file")
            .expect("目录改名沿原文件Operation提交");
        let value: serde_json::Value =
            serde_json::from_str(request.payload.as_deref().unwrap()).unwrap();
        assert_eq!(value["action"], "move");
        assert_eq!(value["path"], source);
        assert_eq!(value["destination"], expected);
        assert!(
            wb(&mut runtime).read_state(|s| s.project_browser.inline.as_ref().unwrap().submitted)
        );
    }
}

#[test]
fn directory_rename_unchanged_empty_and_blur_cancel_without_filesystem_intent() {
    for action in ["unchanged", "empty", "blur", "collision"] {
        let (mut runtime, mut render, _) = directory_fixture("Assets");
        key(&mut runtime, KeyCode::F2, false);
        runtime.render(&mut render);
        match action {
            "empty" => key(&mut runtime, KeyCode::Backspace, false),
            "blur" => {
                runtime.dispatch_event(&UiEvent::Text(TextEvent::new("unsaved")));
                click(&mut runtime, Point::new(750.0, 400.0));
            }
            "collision" => {
                runtime.dispatch_event(&UiEvent::Text(TextEvent::new("Other")));
            }
            _ => {}
        }
        if action != "blur" {
            key(&mut runtime, KeyCode::Enter, false);
        }
        assert!(
            !wb(&mut runtime)
                .take_host_commands()
                .iter()
                .any(|c| c.key == "project/inline_file")
        );
        assert_eq!(
            wb(&mut runtime).read_state(|s| s.project_browser.inline.is_some()),
            action == "collision"
        );
    }
}
