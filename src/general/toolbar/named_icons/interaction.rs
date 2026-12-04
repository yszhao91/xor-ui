//! 原Runtime执行catalog条目，沿原三协议、hover取消与真实键盘焦点。
use super::*;
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, UiRuntime};

fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn dispatch(runtime: &mut UiRuntime, event: UiEvent) -> Option<String> {
    let outcome = runtime.dispatch_event(&event);
    assert!(outcome.application_actions.is_empty());
    assert!(outcome.clipboard_commands.is_empty());
    toolbar(runtime).take_clicked_key()
}
fn fixture(key: &str) -> UiRuntime {
    let mut value = Toolbar::with_config(
        vec![ToolbarItem::button("resource", "原名称", 110.0).with_icon_key(key)],
        ToolbarConfig {
            keyboard_navigation: true,
            ..Default::default()
        },
    )
    .size(320.0, 44.0);
    value.update_transform(&Transform2D::identity());
    UiRuntime::new(value)
}
fn point(runtime: &mut UiRuntime) -> Point {
    let value = toolbar(runtime);
    let rect = value
        .transform
        .local_rect_to_world(value.item_rect("resource").unwrap());
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

#[test]
fn toolbar_catalog_runtime_keeps_one_action_per_gesture_and_cancelled_hover() {
    for key in ["codicon:beaker", "material:readme"] {
        for protocol in 0..3 {
            let mut runtime = fixture(key);
            runtime.synchronize();
            let point = point(&mut runtime);
            assert!(dispatch(&mut runtime, UiEvent::pointer_move(point)).is_none());
            assert_eq!(toolbar(&mut runtime).hovered_key(), Some("resource"));
            let mut events = Vec::new();
            if protocol != 0 {
                events.push(UiEvent::pointer_down(point));
            }
            if protocol == 2 {
                events.push(UiEvent::pointer_up(point));
            }
            events.push(UiEvent::pointer_click(point));
            let actions = events
                .into_iter()
                .filter_map(|event| dispatch(&mut runtime, event))
                .collect::<Vec<_>>();
            assert_eq!(actions, ["resource"]);
            assert!(
                dispatch(&mut runtime, UiEvent::Window(crate::WindowEvent::Unfocused)).is_none()
            );
            assert_eq!(toolbar(&mut runtime).hovered_key(), None);
            toolbar(&mut runtime).set_disabled("resource", true);
            for event in [
                UiEvent::pointer_down(point),
                UiEvent::pointer_up(point),
                UiEvent::pointer_click(point),
            ] {
                assert!(dispatch(&mut runtime, event).is_none());
            }
        }
    }
}

#[test]
fn toolbar_catalog_runtime_real_tab_focus_enter_space_and_repeat_share_original_owner() {
    let mut runtime = fixture("material:readme");
    runtime.synchronize();
    assert!(dispatch(&mut runtime, UiEvent::key_down(KeyCode::Tab)).is_none());
    let id = toolbar(&mut runtime).focus_id();
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(
        toolbar(&mut runtime).focus_indicator_key(),
        Some("resource")
    );
    for key in [KeyCode::Enter, KeyCode::Space] {
        assert_eq!(
            dispatch(&mut runtime, UiEvent::key_down(key)).as_deref(),
            Some("resource")
        );
        let mut repeat = KeyboardEvent::new(key, KeyboardEventType::Down);
        repeat.repeat = true;
        assert!(dispatch(&mut runtime, UiEvent::Keyboard(repeat)).is_none());
        assert!(dispatch(&mut runtime, UiEvent::key_up(key)).is_none());
    }
    toolbar(&mut runtime).set_disabled("resource", true);
    assert!(dispatch(&mut runtime, UiEvent::key_down(KeyCode::Enter)).is_none());
}
