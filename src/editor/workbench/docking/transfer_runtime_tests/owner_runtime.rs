//! 原API双Runtime合同；未挂After接口，不以静态候选声称已运行。
use super::*;
#[path = "owner_runtime/support.rs"]
mod support;
use support::*;

#[test]
fn ai_owner_runtime_move_revokes_source_hover_before_destination_first_move() {
    let mut source = fixture();
    hover_settings(&mut source);
    let original = wb(&mut source).panel_tab_instance(KEY).unwrap();
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    assert_eq!(hovered(&mut source), None, "已移出原Tab必须撤销原窗口hover");
    wb(&mut destination).activate_detached_host();
    render(&mut destination);
    assert_eq!(wb(&mut destination).panel_tab_instance(KEY), Some(original));
    assert_eq!(
        hovered(&mut destination),
        None,
        "目的首帧不能继承源指针高亮"
    );
}

#[test]
fn ai_owner_runtime_same_key_reopen_does_not_inherit_old_tab_hover() {
    let mut source = fixture();
    hover_settings(&mut source);
    let original = wb(&mut source).panel_tab_instance(KEY).unwrap();
    let author = snapshot(&mut source, KEY);
    assert!(wb(&mut source).dock_layout.close_tab_by_key(KEY));
    wb(&mut source).open_chat_editor(KEY, model("replacement"));
    assert_ne!(wb(&mut source).panel_tab_instance(KEY), Some(original));
    source.synchronize();
    render(&mut source);
    assert_eq!(snapshot(&mut source, KEY), author, "原会话作者保留");
    assert_eq!(hovered(&mut source), None, "同key新Tab不是旧悬停实例");
}

#[test]
fn ai_owner_runtime_destination_hover_survives_late_source_leave_and_unfocus() {
    let mut source = fixture();
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    wb(&mut destination).activate_detached_host();
    render(&mut destination);
    hover_settings(&mut destination);
    source.dispatch_event(&UiEvent::pointer_leave());
    source.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    source.synchronize();
    assert_eq!(hovered(&mut destination).as_deref(), Some("settings"));
    destination.dispatch_event(&UiEvent::pointer_leave());
    assert_eq!(hovered(&mut destination), None, "只有新来源Leave撤销原值");
}

#[test]
fn ai_owner_runtime_pending_cancel_preserves_original_body_drag_and_copy() {
    let mut source = fixture();
    let point = body_point(&mut source);
    let body = wb(&mut source).read_state(|s| s.chat_editors[KEY].transcript.edit_target_id());
    source.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(source.pointer_capture(), Some(body));
    assert!(dragging(&mut source));
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    destination.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(source.pointer_capture(), Some(body));
    assert!(dragging(&mut source));
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    source.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(source.pointer_capture(), None);
    assert!(!dragging(&mut source));
    select_message(&mut source, KEY);
    let text =
        wb(&mut source).read_state(|s| s.chat_editors[KEY].transcript.selected_text().unwrap());
    assert!(!text.is_empty());
    assert_eq!(
        source
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write(text)]
    );
}

#[test]
fn ai_owner_runtime_pending_cancel_preserves_original_input_ime_and_undo() {
    let mut source = fixture();
    let input = panel(&mut source, KEY, false);
    click(&mut source, input);
    let before = input_snapshot(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "nihao".into(),
        Some(5),
    )));
    let composing = input_snapshot(&mut source);
    assert_eq!(composing.2.as_deref(), Some("nihao"));
    assert_eq!(source.focused(), Some(composing.0));
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    destination.dispatch_event(&UiEvent::Text(crate::TextEvent::new("外窗不得输入")));
    destination.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit(
        "外窗不得提交".into(),
    )));
    assert_eq!(input_snapshot(&mut source), composing);
    assert_eq!(source.focused(), Some(composing.0));
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit("你好".into())));
    let committed = input_snapshot(&mut source);
    assert_eq!(committed.0, before.0);
    assert!(committed.1.contains("你好"));
    assert_eq!(committed.2, None);
    source.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(input_snapshot(&mut source).1, before.1);
}
