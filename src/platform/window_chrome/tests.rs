//! 窗口按钮整手势与菜单/拖动槽边界；平台调用另由宿主验收。
use super::*;
use crate::core::{KeyboardEvent, KeyboardEventType, Point, UiRuntime};
#[test]
fn controls_emit_once_and_menu_strip_never_drags_window() {
    let mut chrome = WindowChrome::default();
    chrome.set_bounds(Rect::new(0.0, 0.0, 1000.0, 35.0), 400.0);
    chrome.update_transform(&Transform2D::identity());
    let rect = chrome.action_rect(WindowChromeAction::Close).unwrap();
    let mut runtime = UiRuntime::new(chrome);
    let point = Point::new(rect.x + 20.0, 17.0);
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        actions.extend(runtime.dispatch_event(&event).application_actions);
    }
    assert_eq!(actions, vec![WindowChromeAction::Close.action()]);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(100.0, 17.0)))
            .application_actions
            .is_empty()
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(600.0, 17.0)))
            .application_actions,
        vec![WindowChromeAction::Drag.action()]
    );
}
#[test]
fn keyboard_navigation_reaches_native_controls_without_mouse() {
    let mut chrome = WindowChrome::default();
    chrome.set_bounds(Rect::new(0.0, 0.0, 1000.0, 35.0), 400.0);
    let mut runtime = UiRuntime::new(chrome);
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::Tab,
        KeyboardEventType::Down,
    )));
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::End,
        KeyboardEventType::Down,
    )));
    let outcome = runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::Enter,
        KeyboardEventType::Down,
    )));
    assert_eq!(
        outcome.application_actions,
        vec![WindowChromeAction::Close.action()]
    );
}
