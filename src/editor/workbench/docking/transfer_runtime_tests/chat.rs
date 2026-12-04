//! Chat正文选择、原composer和多会话身份跨隐藏失败/接纳保持。
use super::*;
#[test]
fn dock_transfer_pending_chat_keeps_original_selection_draft_and_input_history() {
    let mut source = fixture();
    let before = snapshots(&mut source);
    assert!(wb(&mut source).show_panel_raw("chat:one"));
    render(&mut source);
    let request = request(&mut source, "chat:one");
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    assert_eq!(snapshots(&mut source), before);
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    select_message(&mut source, "chat:one");
    let selected = wb(&mut source).read_state(|s| {
        s.chat_editors["chat:one"]
            .transcript
            .selected_text()
            .unwrap()
    });
    assert_eq!(
        source
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write(selected)]
    );
    let input = panel(&mut source, "chat:one", false);
    click(&mut source, input);
    let id = wb(&mut source).read_state(|s| s.chat_editors["chat:one"].input.id());
    source.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert!(!snapshot(&mut source, "chat:one").draft.contains("实际输入"));
    assert_eq!(source.focused(), Some(id));
}
#[test]
fn dock_transfer_success_chat_keeps_original_body_id_and_other_chats_unchanged() {
    let mut source = fixture();
    let before = snapshots(&mut source);
    assert!(wb(&mut source).show_panel_raw("chat:one"));
    render(&mut source);
    let request = request(&mut source, "chat:one");
    let mut destination = pending(&mut source, &request);
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    wb(&mut destination).activate_detached_host();
    render(&mut destination);
    assert_eq!(snapshots(&mut source), before);
    select_message(&mut destination, "chat:one");
    let selected = wb(&mut destination).read_state(|s| {
        s.chat_editors["chat:one"]
            .transcript
            .selected_text()
            .unwrap()
    });
    assert_eq!(
        destination
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write(selected)]
    );
    let input = panel(&mut destination, "chat:one", false);
    click(&mut destination, input);
    destination.dispatch_event(&UiEvent::Text(crate::TextEvent::new("目的输入")));
    let id = snapshot(&mut destination, "chat:one").input;
    source.synchronize();
    assert_eq!(destination.focused(), Some(id));
    assert_eq!(snapshot(&mut source, "ai_assistant"), before[0]);
    assert_eq!(snapshot(&mut source, "chat:two"), before[2]);
    assert_eq!(snapshot(&mut source, "chat:one").input, before[1].input);
}
