//! 另一已发布Runtime的普通同UUID事件不具备原输入的生命周期资格。
use super::*;
use fixture::*;

fn text_only(source: &mut crate::UiRuntime) -> crate::UiRuntime {
    wb(source).open_text_document("foreign.md", "独立文件".into());
    let (request, mut other) = prepare(source, "text:foreign.md");
    publish(source, &mut other, request);
    assert_eq!(other.focused(), None);
    other
}

#[test]
fn runtime_input_lifecycle_foreign_raw_blur_cannot_commit_original_inspector() {
    let mut source = fixture();
    let original = inspector_draft(&mut source);
    let mut other = text_only(&mut source);
    assert_eq!(source.focused(), Some(original));
    other.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    other.dispatch_event(&UiEvent::Blur(crate::BlurEvent {
        target_id: original.to_string(),
    }));
    assert_eq!(source.focused(), Some(original));
    assert_eq!(
        wb(&mut source)
            .state_snapshot()
            .selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![12., 1.5, -4.])),
        "原焦点没有转换，外窗同UUID Blur不能提交原草稿"
    );
    assert!(wb(&mut source).take_inspector_update().is_none());
    assert!(wb(&mut source).read_state(|state| {
        state
            .selected_inspector()
            .property_grid()
            .is_editing_text_field()
    }));
    source.dispatch_event(&UiEvent::Text(crate::TextEvent::new("6")));
    assert!(wb(&mut source).take_inspector_update().is_none());
}

#[test]
fn runtime_input_lifecycle_foreign_raw_blur_cannot_clear_original_tool_ime() {
    let mut source = fixture();
    let (_, original) = tool(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let before = tool_snapshot(&mut source);
    let mut other = text_only(&mut source);
    assert_eq!(source.focused(), Some(original));
    other.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    other.dispatch_event(&UiEvent::Blur(crate::BlurEvent {
        target_id: original.to_string(),
    }));
    assert_eq!(tool_snapshot(&mut source), before);
    assert!(wb(&mut source).take_tool_panel_requests().is_empty());
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit("你好".into())));
    assert!(tool_snapshot(&mut source).1.contains("你好"));
}

#[test]
fn property_grid_edit_route_foreign_runtime_commands_do_not_edit_shared_original_inspector() {
    let mut source = fixture();
    let original = inspector_draft(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let mut other = text_only(&mut source);
    let (id, rect) = wb(&mut other).read_state(|state| {
        let input = &state.text_documents["foreign.md"].input;
        (
            input.id(),
            input.transform().local_rect_to_world(input.local_bounds()),
        )
    });
    assert!(rect.width > 10. && rect.height > 10.);
    click(&mut other, rect);
    assert_eq!(other.focused(), Some(id));
    let before = inspector_input(&mut source);
    for command in [
        crate::EditCommand::SelectAll,
        crate::EditCommand::Copy,
        crate::EditCommand::Cut,
        crate::EditCommand::Undo,
        crate::EditCommand::Redo,
        crate::EditCommand::Paste,
        crate::EditCommand::Delete,
    ] {
        other.dispatch_event(&UiEvent::Edit(command));
        assert_eq!(inspector_input(&mut source), before);
        assert_eq!(source.focused(), Some(original));
        assert!(wb(&mut source).take_inspector_update().is_none());
    }
}
