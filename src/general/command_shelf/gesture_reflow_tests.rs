//! 宿主消费原Shelf动作后更换目录，尾Click不能发第二个命令。
use super::*;
use crate::{Transform2D, UiRuntime};
fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn items(key: &str) -> Vec<CommandPaletteItem> {
    vec![CommandPaletteItem::new(key, key).group("原工具组")]
}
#[test]
fn original_shelf_consumes_released_action_once_across_host_projection_refresh() {
    let mut value = CommandShelf::default();
    value.set_items(items("old"));
    value.set_bounds(Rect::new(20.0, 30.0, 320.0, 600.0));
    value.update_transform(&Transform2D::identity());
    let layout = value.shelf_layout();
    let rect = value.displayed_rect(layout.items[0].1, &layout);
    let point = Point::new(20.0 + rect.x + 10.0, 30.0 + rect.y + 10.0);
    let mut runtime = UiRuntime::new(value);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("old")
    );
    shelf(&mut runtime).set_items(items("new"));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
#[test]
fn original_search_capture_release_over_tool_does_not_forge_a_shelf_action() {
    let mut value = CommandShelf::default();
    value.set_items(items("command"));
    value.set_bounds(Rect::new(20.0, 30.0, 320.0, 600.0));
    value.search.set_value("command");
    value.update_transform(&Transform2D::identity());
    let layout = value.shelf_layout();
    let rect = value.displayed_rect(layout.items[0].1, &layout);
    let target = Point::new(20.0 + rect.x + 10.0, 30.0 + rect.y + 10.0);
    let id = value.search.id();
    let mut runtime = UiRuntime::new(value);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(70.0, 86.0)));
    assert_eq!(runtime.pointer_capture(), Some(id));
    runtime.dispatch_event(&UiEvent::pointer_move(target));
    runtime.dispatch_event(&UiEvent::pointer_up(target));
    assert!(runtime.pointer_capture().is_none());
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}

#[test]
fn search_text_menu_enter_selects_original_input_instead_of_running_tool() {
    let mut value = CommandShelf::default();
    value.set_items(items("command"));
    value.search.set_value("command");
    value.set_bounds(Rect::new(20.0, 30.0, 320.0, 600.0));
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    runtime.dispatch_event(&UiEvent::pointer(
        Point::new(70.0, 86.0),
        crate::PointerButton::Right,
        crate::PointerPhase::Down,
    ));
    runtime.render(&mut UIRenderContext::new_headless(
        600,
        700,
        crate::Theme::light(),
    ));
    assert!(shelf(&mut runtime).search.text_context_menu_is_open());
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).search.selected_text().as_deref(),
        Some("command")
    );
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    assert!(!shelf(&mut runtime).search.text_context_menu_is_open());
}
