//! 原Runtime下完成/取消手势的目录重排不能执行另一个动作。
use super::*;
use crate::UiRuntime;
fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn items(key: &str) -> Vec<ToolbarItem> {
    vec![ToolbarItem::button(key, key, 72.0)]
}
fn fixture() -> UiRuntime {
    let mut value = Toolbar::new(items("old"));
    value.update_transform(&crate::Transform2D::identity());
    UiRuntime::new(value)
}
#[test]
fn released_action_catalog_refresh_consumes_trailing_click_for_the_whole_gesture() {
    let mut runtime = fixture();
    let point = Point::new(30.0, 20.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("old")
    );
    toolbar(&mut runtime).set_items(items("new"));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        toolbar(&mut runtime).take_clicked_key().is_none(),
        "同一手势尾Click不能执行刚重排到相同位置的new"
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("new")
    );
}
#[test]
fn native_down_click_cannot_activate_another_command_after_async_catalog_replacement() {
    let mut runtime = fixture();
    let point = Point::new(30.0, 20.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    toolbar(&mut runtime).set_items(items("new"));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(toolbar(&mut runtime).take_clicked_key().is_none());
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("new"),
        "原独立Click协议仍可用"
    );
}
#[test]
fn same_action_surviving_reorder_does_not_transfer_its_press_to_a_neighbor() {
    let mut runtime = fixture();
    let point = Point::new(30.0, 20.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    toolbar(&mut runtime).set_items(vec![
        ToolbarItem::button("new", "新动作", 72.0),
        ToolbarItem::button("old", "原动作", 72.0),
    ]);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(toolbar(&mut runtime).take_clicked_key().is_none());
}

mod full_release_tests;
