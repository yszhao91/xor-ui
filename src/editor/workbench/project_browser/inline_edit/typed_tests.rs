//! 通过真实Input提交验证自动后缀、显式覆盖、重名和取消契约。
use super::*;
fn begin(rt: &mut UiRuntime, render: &mut UIRenderContext, action: &str) {
    wb(rt).apply_project_file_ui(&mut EventCtx::default(), action);
    rt.render(render);
    let point = wb(rt).read_state(|s| {
        let input = &s.project_browser.inline.as_ref().unwrap().input;
        let rect = input.transform().local_rect_to_world(input.local_bounds());
        Point::new(rect.x + 8.0, rect.y + rect.height / 2.0)
    });
    click(rt, point);
}

#[test]
fn typed_creation_uses_original_file_request_and_preserves_explicit_extension() {
    for (action, typed, expected) in [
        ("project/new_markdown", "说明", "说明.md"),
        ("project/new_text/rs", "main", "main.rs"),
        ("project/new_text/rs", "override.py", "override.py"),
    ] {
        let (mut rt, mut render, _) = fixture();
        begin(&mut rt, &mut render, action);
        rt.dispatch_event(&UiEvent::Text(TextEvent::new(typed)));
        key(&mut rt, KeyCode::Enter, false);
        let command = wb(&mut rt)
            .take_host_commands()
            .into_iter()
            .find(|c| c.key == "project/inline_file")
            .unwrap();
        let request: serde_json::Value =
            serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
        assert_eq!(request["path"], expected);
        assert_eq!(request["create_new"], true);
        wb(&mut rt).finish_project_inline(None);
        assert_eq!(
            wb(&mut rt).read_state(|s| s.project_browser.selected.clone()),
            Some(expected.into())
        );
    }
}

#[test]
fn suffix_is_applied_before_collision_and_empty_markdown_does_not_create() {
    let (mut rt, mut render, _) = fixture();
    begin(&mut rt, &mut render, "project/new_markdown");
    key(&mut rt, KeyCode::Enter, false);
    assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.is_none()));
    assert!(
        !wb(&mut rt)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "project/inline_file")
    );
    begin(&mut rt, &mut render, "project/new_text/txt");
    rt.dispatch_event(&UiEvent::Text(TextEvent::new("FILE")));
    key(&mut rt, KeyCode::Enter, false);
    assert!(wb(&mut rt).read_state(|s| s.project_browser.inline.as_ref().unwrap().error.is_some()));
    assert!(
        !wb(&mut rt)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "project/inline_file")
    );
}

#[test]
fn all_native_templates_use_typed_creation_after_real_tree_naming() {
    for kind in xor_document::NativeKind::ALL {
        let (mut rt, mut render, _) = fixture();
        begin(
            &mut rt,
            &mut render,
            &format!(
                "project/new_native/{}",
                kind.info().suffix.trim_start_matches('.')
            ),
        );
        rt.dispatch_event(&UiEvent::Text(TextEvent::new("新文档")));
        key(&mut rt, KeyCode::Enter, false);
        let request = wb(&mut rt)
            .take_host_commands()
            .into_iter()
            .find(|c| c.key == "project/inline_file")
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_str(request.payload.as_deref().unwrap()).unwrap();
        assert_eq!(value["action"], "create_native");
        assert_eq!(value["kind"], kind.id());
        assert_eq!(value["path"], format!("新文档{}", kind.info().suffix));
    }
}
