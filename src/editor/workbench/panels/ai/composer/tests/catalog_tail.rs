//! 复用原composer Runtime夹具：目录换位不能把旧按压转给新候选。
use super::*;

fn ready() -> (UiRuntime, UIRenderContext, Point, crate::ComponentId) {
    let (mut runtime, mut render) = fixture();
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent ")));
    runtime.render(&mut render);
    let (popup, focused, ids) = root(&mut runtime).read_state(|state| {
        (
            state.ai_composer.popup,
            state.ai_input.id(),
            state
                .ai_composer
                .candidates
                .iter()
                .map(|item| item.id.clone())
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(ids, ["general", "assets", "scene", "diagnostics"]);
    assert_eq!(runtime.focused(), Some(focused));
    let point = Point::new(
        popup.x + 15.0,
        popup.y + geometry::HEADER + geometry::ROW / 2.0,
    );
    assert!(popup.width > 30.0 && popup.contains(point));
    root(&mut runtime).read_state(|state| {
        if let Some(metrics) = geometry::scrollbar(&state.ai_composer) {
            assert!(!metrics.track.contains(point), "必须命中候选正文而非滚动条");
        }
    });
    (runtime, render, point, focused)
}

fn swap_catalog(runtime: &mut UiRuntime, render: &mut UIRenderContext) {
    let mut model = root(runtime).read_state(|state| state.ai_model.clone());
    let mut catalog = model.composer_catalog.to_vec();
    catalog.swap(0, 1);
    model.composer_catalog = catalog.into();
    assert!(
        root(runtime).set_ai_model(model),
        "经过原宿主模型入口发布目录"
    );
    render.clear();
    runtime.render(render);
    root(runtime).read_state(|state| {
        assert_eq!(state.ai_composer.candidates[0].id, "assets");
        assert_eq!(state.ai_composer.candidates[1].id, "general");
        assert_eq!(state.ai_input.value(), "/agent ");
    });
}

fn gesture(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}

#[test]
fn ai_completion_catalog_reorder_revokes_old_pointer_tail() {
    let (mut runtime, mut render, point, focused) = ready();
    let generation = root(&mut runtime).read_state(|state| state.ai_input.content_generation());
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(runtime.focused(), Some(focused));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
    swap_catalog(&mut runtime, &mut render);
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let actual = root(&mut runtime).ai_input_draft();
    eprintln!("AI_COMPLETION_TAIL original=general current=assets actual={actual:?}");
    assert_eq!(actual, "/agent ", "旧Down不得插入同位置的新候选");
    assert_eq!(runtime.focused(), Some(focused));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.content_generation()),
        generation
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    render.clear();
    runtime.render(&mut render);
    gesture(&mut runtime, point);
    assert_eq!(
        root(&mut runtime).ai_input_draft(),
        "/agent assets ",
        "fresh手势仍可选择当前真实候选"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_unchanged_catalog_status_update_keeps_pointer_choice() {
    let (mut runtime, mut render, point, focused) = ready();
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
    model.status.push_str("原服务状态刷新");
    assert!(root(&mut runtime).set_ai_model(model));
    render.clear();
    runtime.render(&mut render);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_composer.candidates[0].id.clone()),
        "general"
    );
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert_eq!(runtime.focused(), Some(focused));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_reordered_catalog_keeps_original_keyboard_confirmation() {
    let (mut runtime, mut render, _, focused) = ready();
    swap_catalog(&mut runtime, &mut render);
    key(&mut runtime, KeyCode::Down, false, false);
    key(&mut runtime, KeyCode::Enter, false, false);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
    assert_eq!(runtime.focused(), Some(focused));
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[path = "catalog_tail/lifecycle.rs"]
mod lifecycle;

#[path = "catalog_tail/reset_tail.rs"]
mod reset_tail;
