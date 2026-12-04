//! 工具库真实运行时合同：输入、一次执行、分类、滚动捕获与禁用。
use super::*;
use crate::core::{KeyCode, TextEvent, Transform2D, UiRuntime};

fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(height: f32) -> UiRuntime {
    let mut shelf = CommandShelf::default();
    shelf.set_items(vec![
        CommandPaletteItem::new("create/cube", "创建立方体")
            .group("创建")
            .shortcut("Ctrl+N"),
        CommandPaletteItem::new("create/disabled", "不可用工具")
            .group("创建")
            .disabled(true),
        CommandPaletteItem::new("modify/scale", "缩放")
            .group("修改")
            .keywords(["scale"]),
    ]);
    shelf.set_bounds(Rect::new(20.0, 30.0, 380.0, height));
    shelf.update_transform(&Transform2D::identity());
    UiRuntime::new(shelf)
}
fn command_point(runtime: &mut UiRuntime, key: &str) -> Point {
    let shelf = shelf(runtime);
    let layout = shelf.shelf_layout();
    let (_, rect) = layout
        .items
        .iter()
        .find(|(index, _)| shelf.items[*index].action_id == key)
        .unwrap();
    let rect = shelf.displayed_rect(*rect, &layout);
    Point::new(
        rect.x + 20.0 + rect.width / 2.0,
        rect.y + 30.0 + rect.height / 2.0,
    )
}
#[test]
fn real_pointer_sequence_invokes_once_and_disabled_card_never_invokes() {
    let mut runtime = fixture(600.0);
    let point = command_point(&mut runtime, "create/cube");
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
        if let Some(action) = shelf(&mut runtime).take_invoked_action() {
            actions.push(action);
        }
    }
    assert_eq!(actions, ["create/cube"]);
    let point = command_point(&mut runtime, "create/disabled");
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
#[test]
fn search_is_real_input_and_searches_across_selected_category() {
    let mut runtime = fixture(600.0);
    shelf(&mut runtime).category = Some("创建".into());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(80.0, 95.0)));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("scale")));
    assert_eq!(shelf(&mut runtime).search.value(), "scale");
    assert_eq!(shelf(&mut runtime).matching_indices(), [2]);
    let point = command_point(&mut runtime, "modify/scale");
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("modify/scale")
    );
    assert_eq!(shelf(&mut runtime).category.as_deref(), Some("创建"));
}
#[test]
fn overflowing_tools_have_draggable_scrollbar_and_offscreen_tools_cannot_hit() {
    let mut runtime = fixture(360.0);
    shelf(&mut runtime).set_items(
        (0..80)
            .map(|index| {
                CommandPaletteItem::new(format!("tool/{index}"), format!("工具 {index}"))
                    .group("工具")
            })
            .collect(),
    );
    let layout = shelf(&mut runtime).shelf_layout();
    let metrics =
        CollectionScrollbar::metrics(layout.viewport, layout.content_height, 0.0).unwrap();
    let start = Point::new(metrics.thumb.x + 25.0, metrics.thumb.y + 35.0);
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    assert!(runtime.pointer_capture().is_some());
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(start.x, start.y + 60.0)));
    assert!(shelf(&mut runtime).offset > 0.0);
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(start.x, start.y + 60.0)));
    assert!(runtime.pointer_capture().is_none());
    let s = shelf(&mut runtime);
    assert!(
        s.hit_at(
            Point::new(50.0, layout.viewport.bottom() + 12.0),
            &s.shelf_layout()
        )
        .is_none()
    );
    assert!(s.take_invoked_action().is_none());
}
#[test]
fn category_reflow_consumes_trailing_click_and_catalog_update_keeps_search() {
    let mut runtime = fixture(600.0);
    let layout = shelf(&mut runtime).shelf_layout();
    let (_, rect) = layout
        .categories
        .iter()
        .find(|(name, _)| name.as_deref() == Some("修改"))
        .unwrap();
    let point = Point::new(rect.x + 30.0, rect.y + 40.0);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    assert_eq!(shelf(&mut runtime).category.as_deref(), Some("修改"));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    let s = shelf(&mut runtime);
    s.search.set_value("缩放");
    let mut items = s.items.clone();
    items[2].disabled = true;
    s.set_items(items);
    assert_eq!(s.search.value(), "缩放");
    assert_eq!(s.category.as_deref(), Some("修改"));
}
#[test]
fn keyboard_owner_navigates_and_executes_without_borrowing_input_keys() {
    let mut runtime = fixture(600.0);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("create/cube")
    );
}

#[test]
fn enter_from_focused_search_executes_result_without_sending_a_second_action() {
    let mut runtime = fixture(600.0);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(80.0, 95.0)));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("scale")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("modify/scale")
    );
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
