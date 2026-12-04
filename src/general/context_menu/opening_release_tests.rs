//! 原Runtime验证Up打开仅吞一次同button尾Click；真实下一Down/关闭/键盘不被屏蔽。
use super::*;
use crate::{Theme, Transform2D, UiRuntime};

fn menu(runtime: &mut UiRuntime) -> &mut ContextMenu {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut menu = ContextMenu::with_config(
        vec![ContextMenuItem::new("original/action", "原动作")],
        ContextMenuConfig {
            trigger_on_right_click: false,
            ..Default::default()
        },
    );
    menu.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(menu);
    runtime.render(&mut UIRenderContext::new_headless(500, 400, Theme::light()));
    runtime
}
fn opened_from(runtime: &mut UiRuntime, event: UiEvent) {
    assert!(
        runtime
            .dispatch_event(&event)
            .application_actions
            .is_empty()
    );
    menu(runtime).open_at(Point::new(20., 40.));
    menu(runtime).retain_opening_release(&event);
    runtime.synchronize();
    assert!(menu(runtime).is_open());
}
fn item(runtime: &mut UiRuntime) -> Point {
    let row = menu(runtime).panels()[0].rows[0].1;
    Point::new(row.x + row.width * 0.5, row.y + row.height * 0.5)
}

#[test]
fn context_menu_opening_release_consumes_one_same_button_tail_without_outside_close() {
    let mut runtime = fixture();
    let outside = Point::new(400., 300.);
    opened_from(&mut runtime, UiEvent::pointer_up(outside));
    runtime.dispatch_event(&UiEvent::pointer_click(outside));
    assert!(
        menu(&mut runtime).is_open(),
        "Up的尾Click不能关闭刚打开的菜单"
    );
    assert!(menu(&mut runtime).take_clicked_key().is_none());
    runtime.dispatch_event(&UiEvent::pointer_click(outside));
    assert!(
        !menu(&mut runtime).is_open(),
        "下一独立Click仍沿原outside关闭"
    );
}

#[test]
fn context_menu_opening_release_is_button_specific_and_fresh_down_allows_original_item() {
    let mut runtime = fixture();
    opened_from(&mut runtime, UiEvent::pointer_up(Point::new(10., 10.)));
    let point = item(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Right,
        PointerPhase::Click,
    ));
    assert!(menu(&mut runtime).is_open());
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        menu(&mut runtime).take_clicked_key().is_none(),
        "另一个button不能提前取走左键尾资格"
    );
    assert!(menu(&mut runtime).is_open());
    menu(&mut runtime).set_open(false);
    opened_from(&mut runtime, UiEvent::pointer_up(Point::new(10., 10.)));
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        menu(&mut runtime).take_clicked_key().as_deref(),
        Some("original/action")
    );
    assert!(!menu(&mut runtime).is_open());
}

#[test]
fn context_menu_opening_release_close_reopen_click_only_and_keyboard_do_not_inherit_guard() {
    for keyboard in [false, true] {
        let mut runtime = fixture();
        opened_from(&mut runtime, UiEvent::pointer_up(Point::new(10., 10.)));
        menu(&mut runtime).set_open(false);
        let event = if keyboard {
            UiEvent::key_up(KeyCode::Enter)
        } else {
            UiEvent::pointer_click(Point::new(10., 10.))
        };
        opened_from(&mut runtime, event);
        if keyboard {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        } else {
            let point = item(&mut runtime);
            runtime.dispatch_event(&UiEvent::pointer_click(point));
        }
        assert_eq!(
            menu(&mut runtime).take_clicked_key().as_deref(),
            Some("original/action")
        );
    }
}
