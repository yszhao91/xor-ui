//! 仅复用父级原Runtime夹具与公开事件；不直接拼按压或选择状态。
use super::*;

#[test]
fn ai_completion_down_click_and_click_only_keep_original_choice() {
    for down in [true, false] {
        let (mut runtime, _, point, focused) = ready();
        if down {
            runtime.dispatch_event(&UiEvent::pointer_down(point));
        }
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
        assert_eq!(runtime.focused(), Some(focused));
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
    let (mut runtime, _, point, _) = ready();
    let heading = Point::new(
        point.x,
        point.y - geometry::ROW / 2.0 - geometry::HEADER / 2.0,
    );
    runtime.dispatch_event(&UiEvent::pointer_down(heading));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        root(&mut runtime).ai_input_draft(),
        "/agent ",
        "标题Down不能冒充行Click-only"
    );
    gesture(&mut runtime, point);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_wrong_row_up_retains_cancelled_tail_until_fresh_down() {
    let (mut runtime, _, point, _) = ready();
    let next = Point::new(point.x, point.y + geometry::ROW);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(next));
    runtime.dispatch_event(&UiEvent::pointer_click(next));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    gesture(&mut runtime, next);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent assets ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_runtime_leave_cancels_tail_without_editing_input() {
    let (mut runtime, mut render, point, focused) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_leave());
    render.clear();
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    assert_eq!(runtime.focused(), Some(focused));
    gesture(&mut runtime, point);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_preedit_roundtrip_cannot_revive_old_pointer_intent() {
    let (mut runtime, mut render, point, focused) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    render.clear();
    runtime.render(&mut render);
    assert!(root(&mut runtime).read_state(|state| state.ai_input.has_ime_preedit()));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(String::new(), None)));
    render.clear();
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    assert_eq!(runtime.focused(), Some(focused));
    assert!(!root(&mut runtime).read_state(|state| state.ai_input.has_ime_preedit()));
    gesture(&mut runtime, point);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_input_aba_cannot_revive_old_pointer_intent() {
    let (mut runtime, mut render, point, _) = ready();
    let generation = root(&mut runtime).read_state(|state| state.ai_input.content_generation());
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("x")));
    key(&mut runtime, KeyCode::Backspace, false, false);
    render.clear();
    runtime.render(&mut render);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    assert_ne!(
        root(&mut runtime).read_state(|state| state.ai_input.content_generation()),
        generation
    );
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    gesture(&mut runtime, point);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_unrelated_catalog_change_keeps_current_pointer_target() {
    let (mut runtime, mut render, point, _) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    let mut catalog = model.composer_catalog.to_vec();
    catalog.swap(2, 3);
    model.composer_catalog = catalog.into();
    assert!(root(&mut runtime).set_ai_model(model));
    render.clear();
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_window_cancel_keeps_original_focus_recovery() {
    let (mut runtime, mut render, point, _) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(runtime.focused(), None);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    let panel = root(&mut runtime).ai_panel_rect().unwrap();
    let input = input_rect(panel);
    gesture(&mut runtime, Point::new(input.x + 15.0, input.y + 10.0));
    key(&mut runtime, KeyCode::End, false, false);
    render.clear();
    runtime.render(&mut render);
    let popup = root(&mut runtime).read_state(|state| state.ai_composer.popup);
    gesture(
        &mut runtime,
        Point::new(
            popup.x + 15.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        ),
    );
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_escape_keeps_draft_and_fresh_query_confirmation() {
    let (mut runtime, mut render, point, focused) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    key(&mut runtime, KeyCode::Escape, false, false);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    assert_eq!(runtime.focused(), Some(focused));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("g")));
    render.clear();
    runtime.render(&mut render);
    let popup = root(&mut runtime).read_state(|state| state.ai_composer.popup);
    gesture(
        &mut runtime,
        Point::new(
            popup.x + 15.0,
            popup.y + geometry::HEADER + geometry::ROW / 2.0,
        ),
    );
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
