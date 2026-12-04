//! 必须先有真实overlay14；原Tab激活+自然Focus遍历，旧world点不变。
use super::*;

fn at_input(runtime: &mut UiRuntime, key: &str) -> Point {
    let panel = root(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == key)
        .map(|(_, panel)| EditorWorkbench::dock_content_rect(panel))
        .expect("准备阶段必须是真实可见Chat");
    let input = input_rect(panel);
    Point::new(input.x + 15.0, input.y + 8.0)
}

fn old_tail(held: bool, separate_up: bool) {
    let (mut runtime, _) = fixture();
    let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    model.conversation_id = "source-central".into();
    root(&mut runtime).set_size(1440.0, 1000.0);
    root(&mut runtime).open_chat_editor("chat:source-central", model.clone());
    model.conversation_id = "receiver-central".into();
    root(&mut runtime).open_chat_editor("chat:receiver-central", model);
    root(&mut runtime).layout();
    let mut render = UIRenderContext::new_headless(1440, 1000, crate::Theme::light());
    runtime.render(&mut render);
    let receiver = root(&mut runtime)
        .read_state(|state| state.chat_editors["chat:receiver-central"].input.id());
    let receiver_point = at_input(&mut runtime, "chat:receiver-central");
    click(&mut runtime, receiver_point);
    assert_eq!(runtime.focused(), Some(receiver));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ")));
    render.clear();
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.chat_editors["chat:receiver-central"]
            .input
            .value()
            .to_owned()),
        "/agent "
    );
    assert!(root(&mut runtime).activate_panel_tab("chat:source-central"));
    render.clear();
    runtime.render(&mut render);
    let source_point = at_input(&mut runtime, "chat:source-central");
    click(&mut runtime, source_point);
    let source =
        root(&mut runtime).read_state(|state| state.chat_editors["chat:source-central"].input.id());
    assert_ne!(source, receiver);
    assert_eq!(runtime.focused(), Some(source));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ")));
    render.clear();
    runtime.render(&mut render);
    let source_row = root(&mut runtime).read_state(|state| {
        let view = &state.chat_editors["chat:source-central"];
        assert_eq!(view.input.value(), "/agent ");
        assert_eq!(view.composer.candidates.len(), 4);
        assert_eq!(view.composer.candidates[0].id, "general");
        let popup = view.composer.popup;
        assert!(
            popup.width > 0.0 && popup.height >= geometry::HEADER + 4.0 * geometry::ROW,
            "本例必须先满足真实中央浮层绘制，不能把该前置红算旧尾目标红"
        );
        Point::new(
            popup.x + popup.width / 2.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        )
    });
    let source_panel = root(&mut runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "chat:source-central")
        .map(|(_, panel)| EditorWorkbench::dock_content_rect(panel))
        .unwrap();
    assert!(source_panel.contains(source_row));
    if held {
        runtime.dispatch_event(&UiEvent::pointer_down(source_row));
        assert_eq!(runtime.focused(), Some(source));
        assert_eq!(
            runtime.pointer_capture(),
            None,
            "候选正文不能借滚动条捕获构造此例"
        );
    }
    root(&mut runtime).read_state(|state| {
        assert_eq!(
            state.chat_editors["chat:source-central"].input.value(),
            "/agent "
        );
        assert_eq!(
            state.chat_editors["chat:receiver-central"].input.value(),
            "/agent "
        );
        assert_eq!(state.ai_input.value(), "");
    });
    assert!(root(&mut runtime).take_host_commands().is_empty());
    // 使用原Host公开激活入口；旧Down之后不再产生新Down，不注入Focus。
    assert!(root(&mut runtime).activate_panel_tab("chat:receiver-central"));
    render.clear();
    runtime.render(&mut render);
    let visible = root(&mut runtime).dock_layout.get_active_panel_rects();
    assert!(!visible.iter().any(|(key, _)| key == "chat:source-central"));
    let receiver_panel = visible
        .into_iter()
        .find(|(key, _)| key == "chat:receiver-central")
        .map(|(_, panel)| EditorWorkbench::dock_content_rect(panel))
        .unwrap();
    assert_eq!(
        source_panel, receiver_panel,
        "原同组页签切换不能改本例几何前置"
    );
    // 原FocusManager自然到接收页Input；不借activate API强设Input焦点。
    for _ in 0..128 {
        if runtime.focused() == Some(receiver) {
            break;
        }
        key(&mut runtime, KeyCode::Tab, false, false);
        render.clear();
        runtime.render(&mut render);
    }
    assert_eq!(
        runtime.focused(),
        Some(receiver),
        "必须自然Tab到接收Chat的原Input"
    );
    render.clear();
    runtime.render(&mut render);
    let receiver_row = root(&mut runtime).read_state(|state| {
        let view = &state.chat_editors["chat:receiver-central"];
        assert!(view.input.focused && !view.input.has_ime_preedit());
        assert_eq!(view.input.value(), "/agent ");
        assert_eq!(view.composer.candidates.len(), 4);
        assert_eq!(view.composer.candidates[0].id, "general");
        let popup = view.composer.popup;
        assert!(popup.width > 0.0 && popup.height >= geometry::HEADER + 4.0 * geometry::ROW);
        Point::new(
            popup.x + popup.width / 2.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        )
    });
    assert!(receiver_panel.contains(source_row));
    assert!(
        (source_row.x - receiver_row.x).abs() <= 0.01
            && (source_row.y - receiver_row.y).abs() <= 0.01,
        "两真实浮层首行应落在同一个旧world点；不借跨区Move合成原平台不会发出的Click"
    );
    assert_eq!(runtime.focused(), Some(receiver));
    assert!(root(&mut runtime).take_host_commands().is_empty());
    eprintln!(
        "CROSS_CHAT_TAIL_PRECONDITION held={held} separate_up={separate_up} source_deactivated=true natural_tab=true same_old_world_point=true"
    );
    if held && separate_up {
        runtime.dispatch_event(&UiEvent::pointer_up(source_row));
    }
    runtime.dispatch_event(&UiEvent::pointer_click(source_row));
    let actual = root(&mut runtime).read_state(|state| {
        state.chat_editors["chat:receiver-central"]
            .input
            .value()
            .to_owned()
    });
    eprintln!("CROSS_CHAT_TAIL held={held} separate_up={separate_up} actual={actual:?}");
    if held {
        assert_eq!(
            actual, "/agent ",
            "另一Chat的Idle不能把旧按压尾升级为新Click-only"
        );
        click(&mut runtime, source_row);
    }
    assert_eq!(
        root(&mut runtime).read_state(|state| state.chat_editors["chat:receiver-central"]
            .input
            .value()
            .to_owned()),
        "/agent general "
    );
    assert_eq!(runtime.focused(), Some(receiver));
    root(&mut runtime).read_state(|state| {
        assert_eq!(state.chat_editors["chat:source-central"].input.id(), source);
        assert_eq!(
            state.chat_editors["chat:source-central"].input.value(),
            "/agent "
        );
        assert_eq!(state.ai_input.value(), "", "两中央页都不能改侧栏作者");
    });
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn central_pointer_tail_does_not_insert_into_other_focused_chat() {
    for separate_up in [false, true] {
        old_tail(true, separate_up);
    }
}

#[test]
fn fresh_click_only_after_other_chat_activation_is_preserved() {
    old_tail(false, false);
}
