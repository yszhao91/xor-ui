//! 分类键盘与视觉反馈的原Runtime合同；保原网格、Tab与唯一category。
use super::*;
use crate::{ImeEvent, KeyCode, KeyboardEvent, KeyboardEventType, SemanticIcon, TextEvent};
use crate::{Theme, ToolbarGroupStyle, Transform2D, UiRuntime, WindowEvent};

fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut value = CommandShelf::default();
    value.set_items(vec![
        CommandPaletteItem::new("first/a", "第一工具")
            .icon(SemanticIcon::Line)
            .tool_group("first", "第一类", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("second/b", "第二工具")
            .icon(SemanticIcon::Circle)
            .tool_group("second", "第二类", ToolbarGroupStyle::IconAndText),
    ]);
    value.set_bounds(Rect::new(20.0, 30.0, 260.0, 600.0));
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    runtime.render(&mut UIRenderContext::new_headless(700, 720, Theme::light()));
    runtime
}
fn world(value: &CommandShelf, rect: Rect) -> Rect {
    value.transform.local_rect_to_world(rect)
}
fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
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
fn category_rect(runtime: &mut UiRuntime) -> Rect {
    let value = shelf(runtime);
    let layout = value.shelf_layout();
    let rect = layout
        .categories
        .iter()
        .find(|(name, _)| name.as_deref() == Some("第一类"))
        .unwrap()
        .1;
    world(value, rect)
}
fn category_frame(runtime: &mut UiRuntime, rect: Rect) -> Vec<[f32; 4]> {
    let mut ctx = UIRenderContext::new_headless(700, 720, Theme::light());
    runtime.render(&mut ctx);
    ctx.shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|fill| fill.rect == rect)
        .map(|fill| fill.color)
        .collect()
}
fn ctrl_page(runtime: &mut UiRuntime, key: KeyCode, repeat: bool) {
    let mut key = KeyboardEvent::new(key, KeyboardEventType::Down);
    key.ctrl = true;
    key.repeat = repeat;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
}

#[test]
fn shelf_category_controls_keyboard_cycles_only_from_original_body_focus() {
    let mut runtime = fixture();
    let search_point = {
        let value = shelf(&mut runtime);
        center(world(value, value.search_rect()))
    };
    click(&mut runtime, search_point);
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("工具")));
    let (search, toolbar, point) = {
        let value = shelf(&mut runtime);
        let layout = value.shelf_layout();
        let rect = layout
            .items
            .iter()
            .find(|(index, _)| value.items[*index].action_id == "first/a")
            .unwrap()
            .1;
        (
            value.search.id(),
            value.content.borrow().toolbar.focus_id(),
            center(world(value, value.displayed_rect(rect, &layout))),
        )
    };
    click(&mut runtime, point);
    assert_eq!(runtime.focused(), Some(toolbar));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("first/a")
    );
    ctrl_page(&mut runtime, KeyCode::PageDown, false);
    assert_eq!(
        shelf(&mut runtime).selected_category(),
        Some("第一类"),
        "正文持焦时局部Ctrl+PageDown应可切分类"
    );
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    ctrl_page(&mut runtime, KeyCode::PageDown, true);
    assert_eq!(
        shelf(&mut runtime).selected_category(),
        Some("第一类"),
        "repeat不能再次切换"
    );
    ctrl_page(&mut runtime, KeyCode::PageDown, false);
    assert_eq!(shelf(&mut runtime).selected_category(), Some("第二类"));
    ctrl_page(&mut runtime, KeyCode::PageUp, false);
    assert_eq!(shelf(&mut runtime).selected_category(), Some("第一类"));
    ctrl_page(&mut runtime, KeyCode::PageUp, false);
    assert_eq!(shelf(&mut runtime).selected_category(), None);
    assert_eq!(runtime.focused(), Some(toolbar));
    assert_eq!(shelf(&mut runtime).search.id(), search);
    assert_eq!(shelf(&mut runtime).search.value(), "工具");
    click(&mut runtime, search_point);
    assert_eq!(runtime.focused(), Some(search));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Enabled));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("pin".into(), Some(3))));
    assert!(shelf(&mut runtime).search.ime_state.preedit.is_some());
    ctrl_page(&mut runtime, KeyCode::PageDown, false);
    assert_eq!(shelf(&mut runtime).selected_category(), None);
    assert!(shelf(&mut runtime).search.ime_state.preedit.is_some());
    assert_eq!(shelf(&mut runtime).search.value(), "工具");
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}

#[test]
fn shelf_category_controls_hover_press_cancel_and_fresh_down_keep_original_grid() {
    let mut runtime = fixture();
    let rect = category_rect(&mut runtime);
    let point = center(rect);
    let normal = category_frame(&mut runtime, rect);
    assert_eq!(
        normal.len(),
        1,
        "须命中原分类实际背景绘制，不用整帧其它控件代替"
    );
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    let hover = category_frame(&mut runtime, rect);
    assert_ne!(hover, normal, "原可点击分类在真实Move后必须有局部hover反馈");
    runtime.dispatch_event(&UiEvent::pointer_leave());
    assert_eq!(category_frame(&mut runtime, rect), normal);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_ne!(
        category_frame(&mut runtime, rect),
        hover,
        "按压仍由原Shelf.pressed驱动"
    );
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert_eq!(shelf(&mut runtime).selected_category(), None);
        assert!(shelf(&mut runtime).take_invoked_action().is_none());
    }
    click(&mut runtime, point);
    assert_eq!(shelf(&mut runtime).selected_category(), Some("第一类"));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    assert_eq!(
        category_rect(&mut runtime),
        rect,
        "不更改原分类网格或按钮尺寸"
    );
}
