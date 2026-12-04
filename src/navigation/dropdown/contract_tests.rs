//! 下拉入口接入真实菜单树后新增的合同，覆盖旧平面实现无法执行的行为。
use super::*;
use crate::{Theme, Transform2D, UiRuntime};

fn tree() -> Dropdown {
    Dropdown::new(
        "创建",
        vec![
            DropdownItem::new("off", "禁用").disabled(true),
            DropdownItem::new("group", "灯光").children(vec![
                DropdownItem::new("point", "点光源"),
                DropdownItem::new("spot", "聚光灯"),
            ]),
        ],
    )
    .trigger(DropdownTrigger::Click)
    .position(20.0, 30.0)
}
fn control(runtime: &mut UiRuntime) -> &mut Dropdown {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime, width: u32, height: u32) -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless(width, height, Theme::light());
    runtime.render(&mut ctx);
    ctx
}

#[test]
fn focused_trigger_keyboard_opens_navigates_submenu_and_dispatches_leaf_only() {
    let mut runtime = UiRuntime::new(tree());
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Space));
    assert!(control(&mut runtime).focused);
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(control(&mut runtime).popup.hovered_key(), Some("group"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(control(&mut runtime).is_open()); // 分支不能成为命令。
    assert!(control(&mut runtime).clicked_key().is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        control(&mut runtime).take_clicked_key().as_deref(),
        Some("spot")
    );
    assert_eq!(control(&mut runtime).selected_key(), Some("spot"));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn hover_survives_trigger_gap_menu_and_child_then_closes_outside() {
    let mut runtime = UiRuntime::new(tree().trigger(DropdownTrigger::Hover));
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    render(&mut runtime, 640, 480);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(32.0, 46.0)));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(32.0, 64.0)));
    assert!(control(&mut runtime).is_open());
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(32.0, 115.0)));
    let child = control(&mut runtime).popup.command_rect("point").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        child.x + 10.0,
        child.y + 10.0,
    )));
    assert!(control(&mut runtime).is_open());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        child.x + 10.0,
        child.y + 10.0,
    )));
    assert_eq!(
        control(&mut runtime).take_clicked_key().as_deref(),
        Some("point")
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(32.0, 46.0)));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(630.0, 470.0)));
    assert!(!control(&mut runtime).is_open());
    assert!(runtime.overlays().is_empty());
}

#[test]
fn long_dropdown_keyboard_scrolls_and_window_clip_is_restored() {
    let mut dropdown = Dropdown::new(
        "很长的工具标签",
        (0..40)
            .map(|i| DropdownItem::new(format!("item{i}"), "菜单命令"))
            .collect(),
    )
    .position(250.0, 120.0)
    .placement(DropdownPlacement::BottomRight);
    dropdown.set_open(true);
    dropdown.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(dropdown);
    let mut ctx = UIRenderContext::new_headless(320, 180, Theme::light());
    let ancestor = Rect::new(250.0, 120.0, 40.0, 32.0);
    ctx.push_clip(ancestor);
    runtime.render(&mut ctx);
    assert_eq!(ctx.current_clip(), Some(ancestor));
    assert!(control(&mut runtime).popup.command_rect("item39").is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    let row = control(&mut runtime).popup.command_rect("item39").unwrap();
    assert!(row.right() <= 316.0 && row.bottom() <= 176.0);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        row.x + 10.0,
        row.y + 10.0,
    )));
    assert_eq!(
        control(&mut runtime).take_clicked_key().as_deref(),
        Some("item39")
    );
}

#[test]
fn trigger_toggle_keeps_one_overlay_and_empty_binding_closes_it() {
    let mut runtime = UiRuntime::new(tree());
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    let trigger = Point::new(32.0, 46.0);
    runtime.dispatch_event(&UiEvent::pointer_click(trigger));
    runtime.dispatch_event(&UiEvent::pointer_down(trigger));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::pointer_click(trigger));
    assert!(runtime.overlays().is_empty());
    runtime.dispatch_event(&UiEvent::pointer_click(trigger));
    control(&mut runtime).items.clear();
    runtime.dispatch_event(&UiEvent::pointer_move(trigger));
    assert!(runtime.overlays().is_empty());
    assert!(!control(&mut runtime).is_open());
}

#[test]
fn legacy_item_roundtrip_preserves_fields_and_committed_leaf_identity() {
    let items = tree().items;
    let encoded = serde_json::to_string(&items).unwrap();
    let decoded: Vec<DropdownItem> = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded[1].children[0].key, "point");
    assert_eq!(serde_json::to_string(&decoded).unwrap(), encoded);
}
