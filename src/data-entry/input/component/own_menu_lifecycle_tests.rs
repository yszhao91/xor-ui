//! 原Input自己的菜单不能拦截Runtime焦点迁移；选区和历史继续由原Input持有。
use super::*;
use crate::{InputGroup, UiRuntime, WindowEvent};
fn input(runtime: &mut UiRuntime) -> &mut Input {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(640, 360, Theme::light()));
}
fn open(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        PointerPhase::Down,
    ));
    render(runtime);
    assert_eq!(runtime.overlays().len(), 1);
}
fn select_and_compose(runtime: &mut UiRuntime, id: crate::ComponentId) {
    runtime.synchronize_native_focus(id, true);
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
        key: KeyCode::A,
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
        event_type: KeyboardEventType::Down,
    }));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("zhong".into(), Some(5))));
}
fn fixture() -> UiRuntime {
    let mut runtime = UiRuntime::new(
        Input::with_value("原选区")
            .position(20.0, 20.0)
            .size(240.0, 32.0),
    );
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    render(&mut runtime);
    let id = input(&mut runtime).id();
    select_and_compose(&mut runtime, id);
    open(&mut runtime, Point::new(60.0, 36.0));
    runtime
}
#[test]
fn own_text_menu_native_blur_clears_original_ime_and_preserves_selection() {
    let mut runtime = fixture();
    let id = input(&mut runtime).id();
    assert!(input(&mut runtime).text_context_menu_is_open());
    assert!(input(&mut runtime).ime_state.preedit.is_some());
    runtime.synchronize_native_focus(id, false);
    assert!(runtime.focused().is_none());
    assert!(!input(&mut runtime).focused);
    assert!(input(&mut runtime).ime_state.preedit.is_none());
    assert!(input(&mut runtime).ime_state.cursor.is_none());
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("原选区")
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("不能串写")));
    assert_eq!(input(&mut runtime).value(), "原选区");
    runtime.synchronize_native_focus(id, true);
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Commit("新值".into())));
    assert_eq!(input(&mut runtime).value(), "新值");
    assert!(input(&mut runtime).undo_text());
    assert_eq!(input(&mut runtime).value(), "原选区");
}
#[test]
fn own_text_menu_window_blur_clears_focus_and_ime_without_changing_text() {
    let mut runtime = fixture();
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    render(&mut runtime);
    assert!(runtime.focused().is_none());
    assert!(!input(&mut runtime).focused);
    assert!(input(&mut runtime).ime_state.preedit.is_none());
    assert!(input(&mut runtime).ime_state.cursor.is_none());
    assert!(!input(&mut runtime).text_context_menu_is_open());
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("原选区")
    );
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Focused));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("不能串写")));
    assert_eq!(input(&mut runtime).value(), "原选区");
}
#[test]
fn own_text_menu_cannot_swallow_another_original_input_focus() {
    let next = Input::with_value("新输入")
        .position(20.0, 20.0)
        .size(240.0, 32.0);
    let next_id = next.id();
    let old = Input::with_value("原选区")
        .position(320.0, 20.0)
        .size(240.0, 32.0);
    let old_id = old.id();
    let mut group = InputGroup::new();
    group.add_input(next);
    group.add_input(old);
    let mut runtime = UiRuntime::new(group);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    render(&mut runtime);
    select_and_compose(&mut runtime, old_id);
    open(&mut runtime, Point::new(360.0, 36.0));
    runtime.synchronize_native_focus(next_id, true);
    assert_eq!(runtime.focused(), Some(next_id));
    let group = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<InputGroup>()
        .unwrap();
    assert!(!group.inputs[1].focused);
    assert!(group.inputs[1].ime_state.preedit.is_none());
    assert!(group.inputs[1].ime_state.cursor.is_none());
    assert_eq!(group.inputs[1].selected_text().as_deref(), Some("原选区"));
    assert!(group.inputs[0].focused, "原菜单不能吞掉另一原Input的Focus");
}
