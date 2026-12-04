use super::*;
use fixture::*;
#[test]
fn runtime_input_lifecycle_tool_transfer_releases_original_input_ime_focus_and_capture() {
    let mut source = fixture();
    let (rect, original) = tool(&mut source);
    source.dispatch_event(&UiEvent::pointer_down(Point::new(
        rect.x + 4.,
        rect.y + rect.height / 2.,
    )));
    assert_eq!(source.pointer_capture(), Some(original));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let before = tool_snapshot(&mut source);
    assert!(before.2 && before.3);
    let (request, mut target) = prepare(&mut source, "transfer.tool");
    target.synchronize();
    assert_eq!(tool_snapshot(&mut source), before, "Pending候选不清原Input");
    publish(&mut source, &mut target, request);
    assert_eq!(source.focused(), None);
    assert_eq!(source.pointer_capture(), None);
    let after = tool_snapshot(&mut target);
    assert_eq!(
        (after.0, &after.1, after.4),
        (before.0, &before.1, before.4)
    );
    assert!(
        !after.2 && !after.3,
        "原Input必须收到源Runtime唯一Blur，不能残留focused/IME"
    );
    let selection = wb(&mut target).read_state(|state| {
        state.tool_panel_sessions["transfer.tool"].inputs[&"value".into()].selection()
    });
    let rect = tool_rect(&mut target);
    target.dispatch_event(&UiEvent::pointer_move(Point::new(
        rect.right() - 4.,
        rect.y + rect.height / 2.,
    )));
    assert_eq!(
        wb(&mut target).read_state(|state| state.tool_panel_sessions["transfer.tool"].inputs
            [&"value".into()]
            .selection()),
        selection,
        "发布后没有新Down的Move不能延续旧窗口Input拖选"
    );
    click(&mut target, rect);
    assert_eq!(target.focused(), Some(original));
    target.dispatch_event(&UiEvent::Text(crate::TextEvent::new("目标输入")));
    source.synchronize();
    assert_eq!(target.focused(), Some(original));
    assert!(tool_snapshot(&mut target).1.contains("目标输入"));
}
#[test]
fn runtime_input_lifecycle_cancel_keeps_original_tool_ime_draft_and_history_editable() {
    let mut source = fixture();
    let (_, original) = tool(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let before = tool_snapshot(&mut source);
    let (request, mut target) = prepare(&mut source, "transfer.tool");
    target.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    target.synchronize();
    wb(&mut source).cancel_detach_request(request);
    drop(target);
    assert_eq!(tool_snapshot(&mut source), before);
    assert_eq!(source.focused(), Some(original));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit("你好".into())));
    assert!(tool_snapshot(&mut source).1.contains("你好"));
    source.dispatch_event(&UiEvent::Edit(crate::EditCommand::Undo));
    assert_eq!(tool_snapshot(&mut source).1, before.1);
}
