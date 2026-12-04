//! 隐藏目的与已发布文本浮窗都不能关闭另一宿主原Select/IME/hover。
use super::*;
fn session(
    runtime: &mut UiRuntime,
) -> (
    crate::ComponentId,
    bool,
    Option<usize>,
    Option<&'static str>,
) {
    wb(runtime).read_state(|s| {
        let view = &s.ai_transcript.workbench;
        (
            view.session_select.id(),
            view.session_select.is_open,
            view.session_select.hovered_index,
            view.action_hover(),
        )
    })
}
fn source_session() -> UiRuntime {
    let mut runtime = fixture();
    let mut model = model("side");
    model.conversations = [("side", "原会话"), ("other", "另一会话")]
        .into_iter()
        .map(|(id, title)| crate::EditorAiConversationSummary {
            id: id.into(),
            title: title.into(),
            ..Default::default()
        })
        .collect();
    wb(&mut runtime).set_ai_model(model);
    assert!(wb(&mut runtime).show_panel_raw("ai_assistant"));
    render(&mut runtime);
    let bounds = wb(&mut runtime).read_state(|s| {
        let select = &s.ai_transcript.workbench.session_select;
        let t = select.transform.world_transform;
        Rect::new(t.m13, t.m23, select.size.0, select.size.1)
    });
    click(&mut runtime, bounds);
    assert!(session(&mut runtime).1);
    assert!(!runtime.overlays().is_empty());
    runtime
}
#[test]
fn dock_transfer_pending_same_chat_instance_resize_focus_and_failure_preserve_source_select() {
    let mut source = source_session();
    let before = session(&mut source);
    let overlay_ids = source
        .overlays()
        .iter()
        .map(|overlay| overlay.id)
        .collect::<Vec<_>>();
    let request = request(&mut source, "ai_assistant");
    let mut destination = pending(&mut source, &request);
    // 同key、同Tab实例、同共享Select原身份；仅Pending宿主资格阻止副本清理源。
    assert_eq!(
        wb(&mut destination).dock_layout.all_tabs()[0].instance_id(),
        request.tab.instance_id()
    );
    disturb_pending(&mut destination);
    destination.synchronize_native_focus(before.0, true);
    assert_eq!(destination.focused(), None);
    assert_eq!(session(&mut source), before);
    assert_eq!(
        source
            .overlays()
            .iter()
            .map(|overlay| overlay.id)
            .collect::<Vec<_>>(),
        overlay_ids
    );
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    source.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
    assert!(!session(&mut source).1);
    assert!(source.overlays().is_empty());
}
#[test]
fn dock_transfer_pending_chat_preserves_real_source_composition_and_hover() {
    let mut source = fixture();
    assert!(wb(&mut source).show_panel_raw("chat:one"));
    render(&mut source);
    let input = panel(&mut source, "chat:one", false);
    click(&mut source, input);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "nihao".into(),
        Some(5),
    )));
    let (_, rect) = wb(&mut source)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "chat:one")
        .unwrap();
    let settings = panels::ai::geometry::settings_rect(EditorWorkbench::dock_content_rect(rect));
    source.dispatch_event(&UiEvent::pointer_move(Point::new(
        settings.x + 5.,
        settings.y + 5.,
    )));
    let before = wb(&mut source).read_state(|s| {
        let view = &s.chat_editors["chat:one"];
        (
            view.input.id(),
            view.input.ime_state.preedit.clone(),
            view.input.ime_state.cursor,
            view.transcript.workbench.action_hover(),
        )
    });
    assert_eq!(before.1.as_deref(), Some("nihao"));
    assert_eq!(before.3, Some("settings"));
    let request = request(&mut source, "chat:one");
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    let after = wb(&mut source).read_state(|s| {
        let view = &s.chat_editors["chat:one"];
        (
            view.input.id(),
            view.input.ime_state.preedit.clone(),
            view.input.ime_state.cursor,
            view.transcript.workbench.action_hover(),
        )
    });
    assert_eq!(after, before);
    assert_eq!(source.focused(), Some(before.0));
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit("你好".into())));
    assert!(snapshot(&mut source, "chat:one").draft.contains("你好"));
}
#[test]
fn dock_transfer_published_text_window_unfocus_does_not_close_main_chat_controls() {
    let mut source = fixture();
    wb(&mut source).open_text_document("float.md", "原作者".into());
    let request = request(&mut source, "text:float.md");
    let mut destination = pending(&mut source, &request);
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    wb(&mut destination).activate_detached_host();
    render(&mut destination);
    let mut model = model("side");
    model.conversations = vec![crate::EditorAiConversationSummary {
        id: "side".into(),
        title: "原会话".into(),
        ..Default::default()
    }];
    wb(&mut source).set_ai_model(model);
    wb(&mut source).show_panel_raw("ai_assistant");
    render(&mut source);
    let bounds = wb(&mut source).read_state(|s| {
        let select = &s.ai_transcript.workbench.session_select;
        let t = select.transform.world_transform;
        Rect::new(t.m13, t.m23, select.size.0, select.size.1)
    });
    click(&mut source, bounds);
    let before = session(&mut source);
    assert!(before.1);
    destination.synchronize();
    destination.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(session(&mut source), before);
    assert!(!source.overlays().is_empty());
}
