//! 目录旧选区不能吞掉后来的 AI/日志正文快捷键，尤其是删除/剪切和撤销。
use super::*;

#[test]
fn explorer_selection_then_readonly_body_never_dispatches_file_delete_cut_rename_or_restore() {
    for target in ["ai_assistant", "chat:two", "output_log"] {
        let mut runtime = runtime();
        wb(&mut runtime).publish_project_directory(EditorProjectDirectoryPage {
            path: String::new(),
            offset: 0,
            total: 1,
            next_offset: None,
            entries: vec![EditorProjectEntry {
                path: "keep.md".into(),
                name: "keep.md".into(),
                directory: false,
                byte_len: 0,
            }],
        });
        assert!(wb(&mut runtime).read_state(|s| {
            s.project_browser.enabled && s.registered_host_panels.contains_key("explorer")
        }));
        // activate 只激活现有 Tab；此处经原注册面板入口装配并显示真实 Explorer。
        assert!(wb(&mut runtime).show_panel_raw("explorer"));
        render(&mut runtime);
        let (_, bounds) = wb(&mut runtime)
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == "explorer")
            .unwrap();
        let body = wb(&mut runtime).read_state(|s| {
            crate::editor::workbench::project_browser::chrome::root_body(
                EditorWorkbench::dock_content_rect(bounds),
                &s.project_browser.chrome,
            )
        });
        click(&mut runtime, Point::new(body.x + 90.0, body.y + 11.0));
        assert_eq!(
            wb(&mut runtime).read_state(|s| s.project_browser.selected.clone()),
            Some("keep.md".into())
        );
        wb(&mut runtime).take_host_commands();
        let expected = if target == "output_log" {
            select_output(&mut runtime);
            "Engine\t原日志正文🧩"
        } else {
            select_message(&mut runtime, target);
            if target == "ai_assistant" {
                "侧栏正文🧩"
            } else {
                "第二个正文🧩"
            }
        };
        for event in [
            UiEvent::key_down(crate::KeyCode::Delete),
            UiEvent::key_down(crate::KeyCode::F2),
        ] {
            assert!(runtime.dispatch_event(&event).clipboard_commands.is_empty());
        }
        for key in [crate::KeyCode::X, crate::KeyCode::Z] {
            assert!(ctrl(&mut runtime, key).clipboard_commands.is_empty());
        }
        assert!(wb(&mut runtime).take_host_commands().is_empty());
        assert!(wb(&mut runtime).read_state(|s| s.project_browser.inline.is_none()));
        assert!(wb(&mut runtime).read_state(|s| s.project_browser.clipboard.is_none()));
        assert_eq!(
            wb(&mut runtime).read_state(|s| s.project_browser.selected.clone()),
            Some("keep.md".into())
        );
        assert_eq!(
            runtime
                .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
                .clipboard_commands,
            vec![ClipboardCommand::Write(expected.into())]
        );
        if target == "output_log" {
            wb(&mut runtime).read_state(|s| {
                assert_eq!(s.output_log.entries().len(), 1);
                assert_eq!(s.output_log.entries()[0].message, "原日志正文🧩");
            });
        }
    }
}

fn select_output(runtime: &mut UiRuntime) {
    wb(runtime).with_state(|s| {
        s.output_log.clear();
        s.output_log.push(EditorConsoleEntry::new(
            "Engine",
            "原日志正文🧩",
            EditorConsoleLevel::Info,
        ));
    });
    assert!(wb(runtime).show_panel_raw("output_log"));
    render(runtime);
    let (_, bounds) = wb(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "output_log")
        .expect("实际可见 Output 面板");
    let body = panels::output_log::row_viewport(EditorWorkbench::dock_content_rect(bounds)).bounds;
    let point = Point::new(body.x + 75.0, body.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    ctrl(runtime, crate::KeyCode::A);
    let id = wb(runtime).read_state(|s| s.output_log.edit_target_id());
    assert_eq!(runtime.focused(), Some(id));
    assert_ne!(id, wb(runtime).component_id);
}
