//! 原Runtime打开中央Chat；候选浮层必须经原render产生，不注入popup。
use super::*;

fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}

#[test]
fn central_chat_registered_completion_has_real_overlay_and_pointer_acceptance() {
    let (mut runtime, _) = fixture();
    let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    model.conversation_id = "central-completion".into();
    root(&mut runtime).set_size(1440.0, 1000.0);
    root(&mut runtime).open_chat_editor("chat:central-completion", model);
    root(&mut runtime).layout();
    let mut render = UIRenderContext::new_headless(1440, 1000, crate::Theme::light());
    runtime.render(&mut render);
    let panel = root(&mut runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "chat:central-completion")
        .map(|(_, panel)| EditorWorkbench::dock_content_rect(panel))
        .expect("原公开open_chat_editor必须产生真实可见中央页");
    let input = input_rect(panel);
    assert!(input.width > 30.0 && input.height > 10.0);
    let (central, sidebar) = root(&mut runtime).read_state(|state| {
        (
            state.chat_editors["chat:central-completion"].input.id(),
            state.ai_input.id(),
        )
    });
    assert_ne!(central, sidebar);
    click(&mut runtime, Point::new(input.x + 15.0, input.y + 8.0));
    assert_eq!(runtime.focused(), Some(central), "原Input真实点击聚焦");
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ")));
    render.clear();
    runtime.render(&mut render);
    let popup = root(&mut runtime).read_state(|state| {
        let view = &state.chat_editors["chat:central-completion"];
        assert_eq!(view.input.id(), central);
        assert!(view.input.focused && !view.input.has_ime_preedit());
        assert_eq!(view.input.value(), "/agent ");
        assert_eq!(view.model.conversation_id, "central-completion");
        assert_eq!(view.composer.candidates.len(), 4);
        assert_eq!(view.composer.candidates[0].id, "general");
        assert_eq!(state.ai_input.value(), "");
        view.composer.popup
    });
    assert_eq!(runtime.focused(), Some(central));
    assert!(root(&mut runtime).take_host_commands().is_empty());
    eprintln!("CENTRAL_COMPLETION_OVERLAY focused=true catalog=4 actual_popup={popup:?}");
    assert!(
        popup.width > 0.0 && popup.height >= geometry::HEADER + geometry::ROW,
        "中央Chat已有真实注册候选，原render必须产生可见浮层几何"
    );
    let row = Point::new(
        popup.x + popup.width / 2.0,
        popup.y + geometry::HEADER + geometry::ROW / 2.0,
    );
    assert!(
        popup.contains(row) && panel.contains(row),
        "真实行应可沿原Chat指针路由到达"
    );
    click(&mut runtime, row);
    root(&mut runtime).read_state(|state| {
        assert_eq!(
            state.chat_editors["chat:central-completion"].input.value(),
            "/agent general "
        );
        assert_eq!(state.ai_input.value(), "", "中央补全不能改侧栏草稿");
    });
    assert_eq!(runtime.focused(), Some(central));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn sidebar_registered_completion_keeps_real_overlay_and_pointer_acceptance() {
    let (mut runtime, mut render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ge")));
    render.clear();
    runtime.render(&mut render);
    let (popup, input) = root(&mut runtime).read_state(|state| {
        assert_eq!(state.ai_composer.candidates.len(), 1);
        assert_eq!(state.ai_composer.candidates[0].id, "general");
        assert_eq!(state.ai_input.value(), "/agent ge");
        (state.ai_composer.popup, state.ai_input.id())
    });
    assert_eq!(runtime.focused(), Some(input));
    assert!(popup.width > 0.0 && popup.height >= geometry::HEADER + geometry::ROW);
    click(
        &mut runtime,
        Point::new(
            popup.x + popup.width / 2.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        ),
    );
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert_eq!(runtime.focused(), Some(input));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[path = "central_overlay/cross_tail.rs"]
mod cross_tail;

// 仅复用原Runtime、原公共转移入口和真实浮层；不写按压槽、popup或Focus。
fn central_row(runtime: &mut UiRuntime, render: &mut UIRenderContext, key: &str) -> Point {
    runtime.render(render);
    let panel = root(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == key)
        .map(|(_, panel)| EditorWorkbench::dock_content_rect(panel))
        .unwrap();
    let input = input_rect(panel);
    click(runtime, Point::new(input.x + 15.0, input.y + 8.0));
    let id = root(runtime).read_state(|state| state.chat_editors[key].input.id());
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ")));
    render.clear();
    runtime.render(render);
    root(runtime).read_state(|state| {
        let view = &state.chat_editors[key];
        assert_eq!(view.input.value(), "/agent ");
        assert!(view.input.focused && !view.input.has_ime_preedit());
        assert_eq!(view.composer.candidates.len(), 4);
        assert_eq!(view.composer.candidates[0].id, "general");
        let popup = view.composer.popup;
        assert!(popup.width > 0.0 && popup.height >= geometry::HEADER + 4.0 * geometry::ROW);
        let point = Point::new(
            popup.x + popup.width / 2.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        );
        assert!(panel.contains(point));
        point
    })
}

#[test]
fn other_view_render_during_held_completion_preserves_original_acceptance() {
    let (mut runtime, _) = fixture();
    let model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    root(&mut runtime).set_size(1440.0, 1000.0);
    root(&mut runtime).open_chat_editor("chat:held-render", model);
    root(&mut runtime).layout();
    let mut render = UIRenderContext::new_headless(1440, 1000, crate::Theme::light());
    let point = central_row(&mut runtime, &mut render, "chat:held-render");
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    render.clear();
    runtime.render(&mut render);
    root(&mut runtime).read_state(|state| {
        assert_eq!(state.ai_input.value(), "");
        assert!(!state.ai_input.focused, "整帧还须绘制原侧栏的另一Input");
        assert_eq!(
            state.chat_editors["chat:held-render"].input.value(),
            "/agent "
        );
    });
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    root(&mut runtime).read_state(|state| {
        assert_eq!(
            state.chat_editors["chat:held-render"].input.value(),
            "/agent general "
        );
        assert_eq!(state.ai_input.value(), "");
    });
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn late_source_host_events_do_not_consume_destination_completion_press() {
    let (mut source, _) = fixture();
    let model = root(&mut source).read_state(|state| state.ai_model.clone());
    root(&mut source).open_chat_editor("chat:press-owner", model);
    root(&mut source).layout();
    let tab = root(&mut source)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "chat:press-owner")
        .unwrap();
    let request = root(&mut source)
        .prepare_panel_detach(&tab, Point::new(1600.0, 100.0))
        .unwrap();
    let mut detached = root(&mut source)
        .detached_from_container(request.tab.clone(), request.container.clone(), 760.0, 580.0)
        .unwrap();
    root(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    detached.activate_detached_host();
    detached.update_transform(&Transform2D::identity());
    detached.layout();
    let mut destination = UiRuntime::new(detached);
    let mut render = UIRenderContext::new_headless(760, 580, crate::Theme::light());
    let point = central_row(&mut destination, &mut render, "chat:press-owner");
    let id = destination.focused().unwrap();
    assert_ne!(
        root(&mut source).component_id,
        root(&mut destination).component_id
    );
    assert!(
        !root(&mut source)
            .dock_layout
            .contains_tab_key("chat:press-owner")
    );
    destination.dispatch_event(&UiEvent::pointer_down(point));
    source.dispatch_event(&UiEvent::pointer_leave());
    source.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    source.dispatch_event(&UiEvent::pointer_click(point));
    source.synchronize();
    render.clear();
    destination.render(&mut render);
    assert_eq!(destination.focused(), Some(id));
    destination.dispatch_event(&UiEvent::pointer_up(point));
    destination.dispatch_event(&UiEvent::pointer_click(point));
    root(&mut destination).read_state(|state| {
        assert_eq!(
            state.chat_editors["chat:press-owner"].input.value(),
            "/agent general "
        );
        assert_eq!(state.ai_input.value(), "");
    });
    assert!(root(&mut source).take_host_commands().is_empty());
}

#[test]
fn natural_focus_roundtrip_cannot_restore_old_completion_press() {
    let (mut runtime, _) = fixture();
    let model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    root(&mut runtime).set_size(1440.0, 1000.0);
    root(&mut runtime).open_chat_editor("chat:focus-tail", model);
    root(&mut runtime).layout();
    let mut render = UIRenderContext::new_headless(1440, 1000, crate::Theme::light());
    let point = central_row(&mut runtime, &mut render, "chat:focus-tail");
    let input = runtime.focused().unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    key(&mut runtime, KeyCode::Tab, true, false);
    assert_ne!(
        runtime.focused(),
        Some(input),
        "ShiftTab必须真实离开原Input"
    );
    for _ in 0..128 {
        if runtime.focused() == Some(input) {
            break;
        }
        key(&mut runtime, KeyCode::Tab, false, false);
    }
    assert_eq!(
        runtime.focused(),
        Some(input),
        "必须沿原FM自然返回，不注入Focus"
    );
    render.clear();
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.chat_editors["chat:focus-tail"]
            .input
            .value()
            .to_owned()),
        "/agent "
    );
    click(&mut runtime, point);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.chat_editors["chat:focus-tail"]
            .input
            .value()
            .to_owned()),
        "/agent general "
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
