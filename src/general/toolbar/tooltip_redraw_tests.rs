//! 原Runtime提示资格改变必须通知重绘；不伪造hover/keyboard/焦点字段。
use super::*;
use crate::{KeyCode, Theme, Transform2D, UiRuntime};

fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) -> usize {
    let mut ctx = UIRenderContext::new_headless(900, 400, Theme::dark());
    runtime.render(&mut ctx);
    let mut body_color = ctx.theme.colors.bg_popover;
    body_color[3] = 1.0;
    // 只观察原Tooltip实际正文；焦点与边框直边也会进入debug_fill_rects。
    ctx.shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|shape| shape.color == body_color)
        .inspect(|shape| {
            assert!(
                shape.rect.width > 100.0 && shape.rect.height > 0.0,
                "必须绘出原完整标题对应的正文面积，不能用细边或空几何伪报"
            );
        })
        .count()
}
fn fixture() -> (UiRuntime, usize) {
    let mut view = Toolbar::with_config(
        vec![
            ToolbarItem::group("move", "变换", ToolbarGroupStyle::IconsOnly),
            ToolbarItem::button("move", "移动", 76.0)
                .icon(SemanticIcon::Move3D)
                .tooltip("移动工具的完整说明与快捷键 W"),
            ToolbarItem::group("save", "文件", ToolbarGroupStyle::IconAndText),
            ToolbarItem::button("save", "保存", 76.0).icon(SemanticIcon::Save),
        ],
        ToolbarConfig {
            appearance: ToolbarAppearance::Ribbon,
            height: 84.0,
            keyboard_navigation: true,
            show_tooltips: true,
            show_surface: false,
            ..Default::default()
        },
    )
    .position(20.0, 30.0)
    .size(480.0, 84.0);
    view.update_transform(&Transform2D::identity());
    assert_eq!(view.item_rect("move").unwrap().width, 28.0);
    assert_eq!(view.item_rect("save").unwrap().width, 76.0);
    let mut runtime = UiRuntime::new(view);
    runtime.synchronize();
    let baseline = render(&mut runtime);
    assert_eq!(baseline, 0, "无提示状态不得混入其它同色正文");
    (runtime, baseline)
}
fn focus(runtime: &mut UiRuntime, baseline: usize) {
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(outcome.application_actions.is_empty());
    let id = toolbar(runtime).focus_id();
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(toolbar(runtime).focused_key(), Some("move"));
    assert_eq!(toolbar(runtime).hovered_key(), None);
    assert_eq!(toolbar(runtime).tooltip_key(), Some("move"));
    // 原Tooltip确实多绘制一个rounded body；三角箭头不冒充rect观察。
    assert_eq!(render(runtime), baseline + 1);
    assert!(
        !runtime.synchronize().redraw_requested,
        "先清原Runtime dirty再观察事件"
    );
}
fn blank(runtime: &mut UiRuntime) -> Point {
    let view = toolbar(runtime);
    let local = Point::new(view.size.0 - 8.0, 8.0);
    assert!(view.item_key_at_local_point(local, true).is_none());
    let (x, y) = view
        .transform
        .world_transform
        .transform_point(local.x, local.y);
    Point::new(x, y)
}
fn item(runtime: &mut UiRuntime) -> Point {
    let view = toolbar(runtime);
    let rect = view
        .transform
        .local_rect_to_world(view.item_rect("move").unwrap());
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn fresh_hover(runtime: &mut UiRuntime, baseline: usize) {
    let point = item(runtime);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_move(point))
            .redraw_requested
    );
    assert_eq!(toolbar(runtime).tooltip_key(), Some("move"));
    assert_eq!(render(runtime), baseline + 1);
    assert!(
        !runtime
            .dispatch_event(&UiEvent::pointer_move(point))
            .redraw_requested,
        "同一hover重复Move不应被粗暴改为始终重绘"
    );
    let mut commands = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        assert!(
            runtime
                .dispatch_event(&event)
                .application_actions
                .is_empty()
        );
        if let Some(key) = toolbar(runtime).take_clicked_key() {
            commands.push(key);
        }
    }
    assert_eq!(commands, ["move"]);
}

#[test]
fn keyboard_tooltip_blank_move_notifies_original_runtime_redraw() {
    let (mut runtime, baseline) = fixture();
    focus(&mut runtime, baseline);
    let id = runtime.focused();
    let point = blank(&mut runtime);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(runtime.focused(), id);
    assert_eq!(toolbar(&mut runtime).hovered_key(), None);
    assert!(outcome.application_actions.is_empty());
    assert!(
        outcome.redraw_requested,
        "键盘提示被空白Move撤回必须通知原Runtime重绘"
    );
    assert_eq!(render(&mut runtime), baseline);
    assert!(
        !runtime
            .dispatch_event(&UiEvent::pointer_move(point))
            .redraw_requested
    );
    fresh_hover(&mut runtime, baseline);
}

#[test]
fn keyboard_tooltip_leave_notifies_original_runtime_without_blurring_focus() {
    let (mut runtime, baseline) = fixture();
    focus(&mut runtime, baseline);
    let id = runtime.focused();
    let point = blank(&mut runtime);
    let event = UiEvent::pointer(point, crate::PointerButton::Left, PointerPhase::Leave);
    let outcome = runtime.dispatch_event(&event);
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(runtime.focused(), id);
    assert!(outcome.application_actions.is_empty());
    assert!(
        outcome.redraw_requested,
        "键盘提示被Leave撤回必须通知原Runtime重绘"
    );
    assert_eq!(render(&mut runtime), baseline);
    assert!(!runtime.dispatch_event(&event).redraw_requested);
    fresh_hover(&mut runtime, baseline);
}

#[test]
fn escaped_hover_tooltip_same_point_move_notifies_original_runtime_redraw() {
    let (mut runtime, baseline) = fixture();
    focus(&mut runtime, baseline);
    let point = item(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(render(&mut runtime), baseline + 1);
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .redraw_requested
    );
    assert_eq!(toolbar(&mut runtime).hovered_key(), Some("move"));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), Some("move"));
    assert!(
        outcome.redraw_requested,
        "Escape后同点Move恢复原提示必须通知重绘"
    );
    assert_eq!(render(&mut runtime), baseline + 1);
}

#[test]
fn no_tooltip_blank_move_keeps_clean_runtime_and_mixed_group_geometry() {
    let (mut runtime, baseline) = fixture();
    let point = blank(&mut runtime);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert!(!outcome.redraw_requested);
    assert_eq!(runtime.focused(), None);
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert_eq!(toolbar(&mut runtime).item_rect("move").unwrap().width, 28.0);
    assert_eq!(toolbar(&mut runtime).item_rect("save").unwrap().width, 76.0);
}

#[path = "tooltip_redraw_tests/visibility_controls.rs"]
mod visibility_controls;
