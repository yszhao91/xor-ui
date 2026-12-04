//! 分类只沿原真实FM/指针/布局生命周期，组头仍归唯一Toolbar。
use super::*;
use crate::core::ModifierKey;
use crate::{
    KeyCode, KeyboardEvent, KeyboardEventType, SemanticIcon, Theme, Transform2D, UiRuntime,
};

fn value(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn items(reverse: bool) -> Vec<CommandPaletteItem> {
    let mut items = vec![
        CommandPaletteItem::new("first/a", "第一工具")
            .icon(SemanticIcon::Line)
            .tool_group("first", "第一类", crate::ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("second/b", "第二工具")
            .icon(SemanticIcon::Circle)
            .tool_group("second", "第二类", crate::ToolbarGroupStyle::IconAndText),
    ];
    if reverse {
        items.reverse();
    }
    items
}
fn fixture() -> UiRuntime {
    let mut shelf = CommandShelf::default();
    shelf.set_items(items(false));
    shelf.set_bounds(Rect::new(20., 30., 260., 600.));
    shelf.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(shelf);
    render(&mut runtime);
    runtime
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(700, 720, Theme::dark()));
}
fn world(runtime: &mut UiRuntime, rect: Rect) -> Point {
    let rect = value(runtime).transform.local_rect_to_world(rect);
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn category(runtime: &mut UiRuntime) -> Point {
    let rect = value(runtime).category_layout().0[1].1;
    world(runtime, rect)
}
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
fn ctrl_page(runtime: &mut UiRuntime, modifier: Option<ModifierKey>, down: bool) {
    let mut key = KeyboardEvent::new(
        KeyCode::PageDown,
        if down {
            KeyboardEventType::Down
        } else {
            KeyboardEventType::Up
        },
    );
    key.ctrl = true;
    key.alt = modifier == Some(ModifierKey::Alt);
    key.shift = modifier == Some(ModifierKey::Shift);
    key.meta = modifier == Some(ModifierKey::Meta);
    runtime.dispatch_event(&UiEvent::Keyboard(key));
}

#[test]
fn shelf_category_boundaries_keep_original_tab_order_and_only_local_exact_chord() {
    let mut runtime = fixture();
    let (search, body, point) = {
        let shelf = value(&mut runtime);
        let search = shelf.search.id();
        let body = shelf.content.borrow().toolbar.focus_id();
        let rect = shelf.search_rect();
        (search, body, world(&mut runtime, rect))
    };
    click(&mut runtime, point);
    assert_eq!(runtime.focused(), Some(search));
    ctrl_page(&mut runtime, None, true);
    assert_eq!(value(&mut runtime).selected_category(), None);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(body), "分类不能新增第三个Tab目标");
    for modifier in [
        Some(ModifierKey::Alt),
        Some(ModifierKey::Shift),
        Some(ModifierKey::Meta),
    ] {
        ctrl_page(&mut runtime, modifier, true);
        assert_eq!(value(&mut runtime).selected_category(), None);
    }
    ctrl_page(&mut runtime, None, false);
    assert_eq!(value(&mut runtime).selected_category(), None);
    ctrl_page(&mut runtime, None, true);
    assert_eq!(value(&mut runtime).selected_category(), Some("第一类"));
    let mut backwards = KeyboardEvent::new(KeyCode::Tab, KeyboardEventType::Down);
    backwards.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(backwards));
    assert_eq!(runtime.focused(), Some(search));
    let mut other = fixture();
    let rect = value(&mut other).search_rect();
    let point = world(&mut other, rect);
    click(&mut other, point);
    ctrl_page(&mut other, None, true);
    assert_eq!(value(&mut other).selected_category(), None);
    assert_eq!(value(&mut runtime).selected_category(), Some("第一类"));
    assert!(value(&mut runtime).take_invoked_action().is_none());
    assert!(value(&mut other).take_invoked_action().is_none());
}

#[test]
fn shelf_category_boundaries_source_reorder_cancels_old_release_then_fresh_down_works() {
    let mut runtime = fixture();
    let point = category(&mut runtime);
    let (search, body) = {
        let shelf = value(&mut runtime);
        (shelf.search.id(), shelf.content.borrow().toolbar.focus_id())
    };
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(value(&mut runtime).pressed.is_some());
    value(&mut runtime).set_items(items(true));
    runtime.synchronize();
    render(&mut runtime);
    assert!(value(&mut runtime).hovered_category.is_none());
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert_eq!(value(&mut runtime).selected_category(), None);
        assert!(value(&mut runtime).take_invoked_action().is_none());
    }
    click(&mut runtime, point);
    assert_eq!(value(&mut runtime).selected_category(), Some("第二类"));
    assert_eq!(value(&mut runtime).search.id(), search);
    assert_eq!(
        value(&mut runtime).content.borrow().toolbar.focus_id(),
        body
    );
}

#[test]
fn shelf_category_boundaries_effective_relayout_cancels_only_category_owner_hover() {
    let mut runtime = fixture();
    let (key, point) = {
        let shelf = value(&mut runtime);
        let layout = shelf.shelf_layout();
        let content = shelf.content.borrow();
        let key = content.toolbar.items[content.groups[0].header].key.clone();
        let rect = shelf.displayed_rect(layout.groups[0].2, &layout);
        drop(content);
        (key, world(&mut runtime, rect))
    };
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(
        value(&mut runtime).content.borrow().toolbar.hovered_key(),
        Some(key.as_str())
    );
    assert!(value(&mut runtime).hovered_category.is_none());
    let point = category(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert!(value(&mut runtime).hovered_category.is_some());
    assert!(
        value(&mut runtime)
            .content
            .borrow()
            .toolbar
            .hovered_key()
            .is_none()
    );
    value(&mut runtime).set_bounds(Rect::new(20., 30., 260., 600.));
    value(&mut runtime).update_transform(&Transform2D::identity());
    render(&mut runtime);
    assert!(
        value(&mut runtime).hovered_category.is_some(),
        "同几何dirty不能丢hover"
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    value(&mut runtime).set_bounds(Rect::new(20., 30., 96., 600.));
    value(&mut runtime).update_transform(&Transform2D::identity());
    render(&mut runtime);
    assert!(value(&mut runtime).hovered_category.is_none());
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert_eq!(value(&mut runtime).selected_category(), None);
    }
    let point = category(&mut runtime);
    click(&mut runtime, point);
    assert_eq!(value(&mut runtime).selected_category(), Some("第一类"));
    assert!(value(&mut runtime).take_invoked_action().is_none());
}
