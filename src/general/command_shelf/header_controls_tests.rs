//! 原Runtime组头键盘/hover合同；仅观察真实组件，不伪造焦点或按压。
use super::*;
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, SemanticIcon, Theme, ToolbarGroupStyle};
use crate::{Transform2D, UiRuntime, WindowEvent};

fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut value = CommandShelf::default();
    value.set_items(vec![
        CommandPaletteItem::new("first/a", "第一工具")
            .icon(SemanticIcon::Line)
            .tool_group("first", "第一组", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("first/disabled", "禁用工具")
            .icon(SemanticIcon::Circle)
            .disabled(true)
            .tool_group("first", "第一组", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("second/b", "第二工具")
            .icon(SemanticIcon::Curve)
            .tool_group("second", "第二组", ToolbarGroupStyle::IconAndText),
    ]);
    value.set_bounds(Rect::new(20.0, 30.0, 240.0, 600.0));
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    frame(&mut runtime);
    runtime
}
fn frame(runtime: &mut UiRuntime) -> Vec<u8> {
    let mut ctx = UIRenderContext::new_headless(700, 720, Theme::light());
    runtime.render(&mut ctx);
    bytemuck::cast_slice(&ctx.shape_renderer.vertices).to_vec()
}
fn group_point(runtime: &mut UiRuntime) -> Point {
    let value = shelf(runtime);
    let layout = value.shelf_layout();
    let rect = layout
        .groups
        .iter()
        .find(|(id, _, _)| id == "first")
        .unwrap()
        .2;
    let rect = value
        .transform
        .local_rect_to_world(value.displayed_rect(rect, &layout));
    Point::new(rect.x + 8.0, rect.y + rect.height * 0.5)
}
fn tool_point(runtime: &mut UiRuntime) -> Point {
    let value = shelf(runtime);
    let layout = value.shelf_layout();
    let rect = layout
        .items
        .iter()
        .find(|(index, _)| value.items[*index].action_id == "first/a")
        .unwrap()
        .1;
    let rect = value
        .transform
        .local_rect_to_world(value.displayed_rect(rect, &layout));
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

#[test]
fn shelf_header_controls_keyboard_reaches_disclosure_and_preserves_original_author() {
    let mut runtime = fixture();
    let (search, toolbar) = {
        let value = shelf(&mut runtime);
        (value.search.id(), value.content.borrow().toolbar.focus_id())
    };
    let point = tool_point(&mut runtime);
    click(&mut runtime, point);
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("first/a")
    );
    assert_eq!(runtime.focused(), Some(toolbar));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.focused_key(),
        Some("toolbar/group/first"),
        "原Toolbar键盘导航必须能到达真实组头"
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(shelf(&mut runtime).collapsed.contains("first"));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    let mut repeat = KeyboardEvent::new(KeyCode::Enter, KeyboardEventType::Down);
    repeat.repeat = true;
    runtime.dispatch_event(&UiEvent::Keyboard(repeat));
    assert!(
        shelf(&mut runtime).collapsed.contains("first"),
        "repeat不能二次切换"
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Space));
    assert!(!shelf(&mut runtime).collapsed.contains("first"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.focused_key(),
        Some("first/a")
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    assert_ne!(
        shelf(&mut runtime).content.borrow().toolbar.focused_key(),
        Some("first/disabled")
    );
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    assert_eq!(shelf(&mut runtime).search.id(), search);
    assert!(shelf(&mut runtime).search.value().is_empty());
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.focus_id(),
        toolbar
    );
}

#[test]
fn shelf_header_controls_hover_pressed_cancel_and_fresh_down_use_original_owner() {
    let mut runtime = fixture();
    let point = group_point(&mut runtime);
    let normal = frame(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.hovered_key(),
        Some("toolbar/group/first"),
        "真实可点击组头必须沿原Toolbar有hover资格"
    );
    let hover = frame(&mut runtime);
    assert_ne!(normal, hover, "组头hover必须产生真实原绘制反馈");
    runtime.dispatch_event(&UiEvent::pointer_leave());
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.hovered_key(),
        None
    );
    assert_eq!(frame(&mut runtime), normal);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_ne!(frame(&mut runtime), hover, "原组头按下必须有反馈");
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert!(!shelf(&mut runtime).collapsed.contains("first"));
        assert!(shelf(&mut runtime).take_invoked_action().is_none());
    }
    click(&mut runtime, point);
    assert!(shelf(&mut runtime).collapsed.contains("first"));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
}
