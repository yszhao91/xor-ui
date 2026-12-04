//! 真实运行时证明Slash目录/Tab确认/空候选发送与当前caret引用替换。
use super::*;
use crate::core::{KeyboardEvent, KeyboardEventType, Point, TextEvent, UiRuntime};
use crate::editor::workbench::{EditorAiModel, EditorEntity};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> (UiRuntime, UIRenderContext) {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.set_ai_model(EditorAiModel {
        composer_catalog: [
            ("general", "通用助手"),
            ("assets", "资源助手"),
            ("scene", "场景助手"),
            ("diagnostics", "诊断助手"),
        ]
        .into_iter()
        .map(|(id, label)| EditorAiSuggestion {
            kind: EditorAiSuggestionKind::Agent,
            id: id.into(),
            label: label.into(),
            description: format!("Agent · {label}的已注册说明"),
            insert_text: format!("/agent {id}"),
        })
        .collect(),
        ..Default::default()
    });
    workbench.with_state(|s| s.entities = vec![EditorEntity::new("blue", "蓝色实体")]);
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut render);
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    let input = input_rect(panel);
    let point = Point::new(input.x + 15.0, input.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    (runtime, render)
}
fn key(
    runtime: &mut UiRuntime,
    code: KeyCode,
    shift: bool,
    ctrl: bool,
) -> crate::core::RuntimeOutcome {
    let mut key = KeyboardEvent::new(code, KeyboardEventType::Down);
    key.shift = shift;
    key.ctrl = ctrl;
    runtime.dispatch_event(&UiEvent::Keyboard(key))
}
#[test]
fn actual_directive_partial_id_and_tab_select_real_catalog_without_send() {
    let (mut runtime, mut render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ge")));
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_composer.candidates.len()),
        1
    );
    root(&mut runtime).read_state(|s| {
        let candidate = &s.ai_composer.candidates[0];
        assert_eq!(candidate.id, "general");
        assert_eq!(candidate.description, "Agent · 通用助手的已注册说明");
        assert_eq!(candidate.insert_text, "/agent general");
    });
    let focused = root(&mut runtime).read_state(|s| s.ai_input.id());
    assert_eq!(
        key(&mut runtime, KeyCode::Tab, false, false).focused,
        Some(focused)
    );
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_input.value().to_string()),
        "/agent general "
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_ne!(
        key(&mut runtime, KeyCode::Tab, true, false).focused,
        Some(focused),
        "ShiftTab仍走原焦点遍历"
    );
}

#[test]
fn completion_does_not_accept_or_move_focus_from_command_tab_chords() {
    let (mut runtime, mut render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ge")));
    runtime.render(&mut render);
    let focused = root(&mut runtime).read_state(|state| state.ai_input.id());
    for (ctrl, alt, meta) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut keyboard = KeyboardEvent::new(KeyCode::Tab, KeyboardEventType::Down);
        keyboard.ctrl = ctrl;
        keyboard.alt = alt;
        keyboard.meta = meta;
        let outcome = runtime.dispatch_event(&UiEvent::Keyboard(keyboard));
        assert_eq!(outcome.focused, Some(focused));
        assert_eq!(
            root(&mut runtime).read_state(|state| state.ai_input.value().to_string()),
            "/agent ge"
        );
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
}
#[test]
fn no_registered_match_enter_passes_to_original_submit() {
    let (mut runtime, _render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/no_registered_match")));
    assert!(root(&mut runtime).read_state(|s| s.ai_composer.candidates.is_empty()));
    key(&mut runtime, KeyCode::Enter, false, false);
    assert!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .any(|c| c.key == "ai/submit")
    );
}
#[test]
fn actual_caret_reference_acceptance_replaces_whole_token_preserves_tail() {
    let (mut runtime, mut render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("看 @蓝色 后缀保留")));
    key(&mut runtime, KeyCode::Home, false, true);
    for _ in 0..4 {
        key(&mut runtime, KeyCode::Right, false, false);
    }
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_composer.candidates.len()),
        1
    );
    key(&mut runtime, KeyCode::Enter, false, false);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_input.value().to_string()),
        "看 @entity:blue  后缀保留"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn actual_completion_scrollbar_pages_drags_and_cancels_without_selecting() {
    let (mut runtime, mut render) = fixture();
    root(&mut runtime).set_ai_model(EditorAiModel {
        composer_catalog: (0..32)
            .map(|index| EditorAiSuggestion {
                kind: EditorAiSuggestionKind::Agent,
                id: format!("registered_agent_{index}"),
                label: format!("Agent {index}"),
                description: "已注册候选fixture".into(),
                insert_text: format!("/agent registered_agent_{index}"),
            })
            .collect(),
        ..Default::default()
    });
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/")));
    runtime.render(&mut render);
    let (metrics, panel) = root(&mut runtime).read_state(|s| {
        (
            geometry::scrollbar(&s.ai_composer).unwrap(),
            s.ai_composer.popup,
        )
    });
    assert!(
        panel.y < root(&mut runtime).ai_panel_rect().unwrap().y,
        "浮层应跨出底部panel而非被父clip遮住"
    );
    let down = Point::new(metrics.thumb.x + 2.0, metrics.thumb.y + 4.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(down))
            .pointer_capture
            .is_some()
    );
    let moved = Point::new(down.x, down.y + 80.0);
    runtime.dispatch_event(&UiEvent::pointer_move(moved));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(moved))
            .pointer_capture
            .is_none()
    );
    runtime.dispatch_event(&UiEvent::pointer_click(moved));
    let after_drag = root(&mut runtime).read_state(|s| s.ai_composer.scroll_row);
    assert!(after_drag > 0);
    runtime.render(&mut render);
    let metrics = root(&mut runtime).read_state(|s| geometry::scrollbar(&s.ai_composer).unwrap());
    let page = Point::new(metrics.track.x + 2.0, metrics.track.bottom() - 4.0);
    runtime.dispatch_event(&UiEvent::pointer_down(page));
    runtime.dispatch_event(&UiEvent::pointer_up(page));
    runtime.dispatch_event(&UiEvent::pointer_click(page));
    assert!(root(&mut runtime).read_state(|s| s.ai_composer.scroll_row) > after_drag);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_input.value().to_string()),
        "/"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    runtime.render(&mut render);
    let thumb =
        root(&mut runtime).read_state(|s| geometry::scrollbar(&s.ai_composer).unwrap().thumb);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(
                thumb.x + 2.0,
                thumb.y + 3.0
            )))
            .pointer_capture
            .is_some()
    );
    assert!(
        key(&mut runtime, KeyCode::Escape, false, false)
            .pointer_capture
            .is_none()
    );
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("g")));
    runtime.render(&mut render);
    let thumb =
        root(&mut runtime).read_state(|s| geometry::scrollbar(&s.ai_composer).unwrap().thumb);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(
                thumb.x + 2.0,
                thumb.y + 3.0
            )))
            .pointer_capture
            .is_some()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::Window(crate::core::WindowEvent::Unfocused))
            .pointer_capture
            .is_none()
    );
    assert!(root(&mut runtime).read_state(|s| s.ai_composer.drag.is_none()));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn add_context_from_unfocused_composer_uses_original_reference_catalog_and_undo() {
    let (mut runtime, _) = fixture();
    root(&mut runtime).set_size(1200., 1600.);
    root(&mut runtime).layout();
    let mut render = UIRenderContext::new_headless(1200, 1600, crate::Theme::light());
    runtime.dispatch_event(&UiEvent::Window(crate::core::WindowEvent::Unfocused));
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    assert!(!super::super::geometry::compact(panel));
    runtime.render(&mut render);
    let add = super::super::geometry::add_context_rect(panel);
    let point = Point::new(add.x + 12., add.y + 12.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    runtime.render(&mut render);
    root(&mut runtime).read_state(|state| {
        assert!(state.ai_input.focused);
        assert_eq!(state.ai_input.value(), "@");
        assert!(state.ai_composer.candidates.iter().any(|c| c.id == "blue"));
    });
    key(&mut runtime, KeyCode::Z, false, true);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.ai_input.value().to_owned()),
        ""
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[path = "tests/catalog_tail.rs"]
mod catalog_tail;

#[path = "tests/central_overlay.rs"]
mod central_overlay;
