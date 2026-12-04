//! 实际Runtime下多组滚动/重排时仅保留原Toolbar动作流。
use super::*;
use crate::{KeyCode, SemanticIcon, ToolbarGroupStyle as S, Transform2D, UiRuntime};
fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut shelf = CommandShelf::default();
    shelf.set_items(
        (0..60)
            .map(|index| {
                CommandPaletteItem::new(format!("line/{index}"), format!("线段{index}"))
                    .icon(SemanticIcon::Line)
                    .tool_group(
                        if index < 30 { "first" } else { "second" },
                        if index < 30 { "绘制一" } else { "绘制二" },
                        if index < 30 {
                            S::IconsOnly
                        } else {
                            S::IconAndText
                        },
                    )
            })
            .collect(),
    );
    shelf.set_bounds(Rect::new(20.0, 30.0, 320.0, 360.0));
    shelf.update_transform(&Transform2D::identity());
    UiRuntime::new(shelf)
}
#[test]
fn group_collapse_reflow_consumes_following_click_without_invoking_a_new_button() {
    let mut runtime = fixture();
    let s = shelf(&mut runtime);
    let layout = s.shelf_layout();
    let rect = layout.groups[0].2;
    let point = Point::new(20.0 + rect.x + 8.0, 30.0 + layout.viewport.y + rect.y + 8.0);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
        assert!(shelf(&mut runtime).take_invoked_action().is_none());
    }
    assert!(shelf(&mut runtime).collapsed.contains("first"));
    assert_eq!(shelf(&mut runtime).shelf_layout().items.len(), 30);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(!shelf(&mut runtime).collapsed.contains("first"));
}
#[test]
fn focused_toolbar_end_reveals_last_tool_without_registering_another_keyboard_author() {
    let mut runtime = fixture();
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    let s = shelf(&mut runtime);
    assert_eq!(s.content.borrow().toolbar.focused_key(), Some("line/59"));
    assert!(s.offset > 0.0);
    let layout = s.shelf_layout();
    let rect = layout
        .items
        .iter()
        .find(|(index, _)| s.items[*index].action_id == "line/59")
        .unwrap()
        .1;
    let displayed = s.displayed_rect(rect, &layout);
    assert!(displayed.bottom() <= layout.viewport.bottom() + 0.001);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("line/59")
    );
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
#[test]
fn narrow_width_and_zero_viewport_do_not_leave_invisible_action_hits() {
    let mut runtime = fixture();
    let s = shelf(&mut runtime);
    s.set_bounds(Rect::new(20.0, 30.0, 30.0, 180.0));
    let layout = s.shelf_layout();
    assert!(layout.items.iter().all(|(_, rect)| rect.width == 0.0));
    let point = Point::new(30.0, 30.0 + layout.viewport.y);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
