//! 竖向功能页的真实运行时序列与滚动命中，不用另一套事件路由。
use super::*;
use crate::core::{Point, SemanticIcon, UiRuntime, WheelEvent};
fn rail(runtime: &mut UiRuntime) -> &mut NavigationRail {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn runtime(count: usize) -> UiRuntime {
    let mut rail = NavigationRail::default();
    rail.set_items(
        (0..count)
            .map(|index| {
                ToolbarItem::toggle(format!("panel/{index}"), "工具", 52.0)
                    .icon(SemanticIcon::CommandPalette)
            })
            .collect(),
    );
    rail.set_bounds(Rect::new(12.0, 20.0, 60.0, 240.0));
    rail.update_transform(&Transform2D::identity());
    UiRuntime::new(rail)
}
#[test]
fn vertical_tab_full_press_sequence_emits_once_and_external_selection_wins() {
    let mut runtime = runtime(4);
    let rect = rail(&mut runtime).item_rect("panel/1").unwrap();
    let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
        if let Some(action) = rail(&mut runtime).take_invoked_action() {
            actions.push(action);
        }
        rail(&mut runtime).select(Some("panel/1"));
    }
    assert_eq!(actions, ["panel/1"]);
    assert_eq!(
        rail(&mut runtime)
            .toolbar()
            .items
            .iter()
            .filter(|item| item.active)
            .count(),
        1
    );
}
#[test]
fn overflow_scrolls_and_hit_rect_moves_with_original_scrollview() {
    let mut runtime = runtime(40);
    let before = rail(&mut runtime).item_rect("panel/10").unwrap();
    let wheel = WheelEvent {
        modifiers: Default::default(),
        position: Point::new(40.0, 120.0),
        delta_x: 0.0,
        delta_y: -5.0,
        wheel_type: crate::core::WheelType::Line,
    };
    runtime.dispatch_event(&UiEvent::Wheel(wheel));
    let after = rail(&mut runtime).item_rect("panel/10").unwrap();
    assert!(after.y < before.y);
    assert!(rail(&mut runtime).scroll.scroll_offset.y > 0.0);
    assert!(rail(&mut runtime).scroll.content_size.1 > 240.0);
}
#[test]
fn disabled_external_panel_does_not_dispatch_or_override_selection() {
    let mut runtime = runtime(4);
    rail(&mut runtime).set_item_disabled("panel/1", true);
    let rect = rail(&mut runtime).item_rect("panel/1").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + 10.0,
        rect.y + 10.0,
    )));
    assert!(rail(&mut runtime).take_invoked_action().is_none());
}
#[test]
fn pinned_settings_survives_scrolling_and_resizing_and_keyboard_skips_disabled() {
    use crate::{KeyCode, KeyboardEvent, KeyboardEventType};
    let mut runtime = runtime(40);
    let nav = rail(&mut runtime);
    nav.set_footer_items(vec![ToolbarItem::button("settings", "设置", 52.0)]);
    nav.set_bounds(Rect::new(12.0, 20.0, 60.0, 240.0));
    let before = nav.item_rect("settings").unwrap();
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        position: Point::new(40.0, 80.0),
        delta_x: 0.0,
        delta_y: -5.0,
        wheel_type: crate::WheelType::Line,
    }));
    assert_eq!(rail(&mut runtime).item_rect("settings").unwrap(), before);
    rail(&mut runtime).set_item_disabled("panel/1", true);
    let first = rail(&mut runtime).item_rect("panel/0").unwrap();
    // 当前滚动区已移走首项，先回 Home；使用真实设置按钮获取导航焦点。
    let point = Point::new(before.x + 10.0, before.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    rail(&mut runtime).take_invoked_action();
    for key in [KeyCode::Home, KeyCode::Down, KeyCode::Enter] {
        runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
            key,
            KeyboardEventType::Down,
        )));
    }
    assert_eq!(
        rail(&mut runtime).take_invoked_action().as_deref(),
        Some("panel/2")
    );
    assert!(rail(&mut runtime).item_rect("panel/2").unwrap().y >= 20.0);
    rail(&mut runtime).set_bounds(Rect::new(12.0, 20.0, 48.0, 110.0));
    let settings = rail(&mut runtime).item_rect("settings").unwrap();
    assert!(settings.bottom() <= 130.0);
    assert!(first.height > 0.0);
}
