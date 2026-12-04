//! 三原协议与取消边界；真实Runtime派发，不写私有按压/完成字段。
use super::*;
use crate::{KeyCode, Theme, Transform2D, UiRuntime};
mod cancellation;
mod identity;
mod protocols;

fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut toolbar = Toolbar::with_config(
        vec![ToolbarItem::toggle("old", "原动作", 72.)],
        ToolbarConfig {
            keyboard_navigation: true,
            ..Default::default()
        },
    )
    .position(20., 30.)
    .size(320., 44.);
    toolbar.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(toolbar);
    runtime.render(&mut UIRenderContext::new_headless(400, 120, Theme::light()));
    runtime
}
fn point(runtime: &mut UiRuntime, key: &str) -> Point {
    let toolbar = toolbar(runtime);
    let rect = toolbar
        .transform
        .local_rect_to_world(toolbar.item_rect(key).unwrap());
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn dispatch(runtime: &mut UiRuntime, event: UiEvent) -> Option<String> {
    assert!(
        runtime
            .dispatch_event(&event)
            .application_actions
            .is_empty()
    );
    toolbar(runtime).take_clicked_key()
}
fn full(runtime: &mut UiRuntime, point: Point) -> Vec<String> {
    [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ]
    .into_iter()
    .filter_map(|event| dispatch(runtime, event))
    .collect()
}
fn reordered(runtime: &mut UiRuntime) {
    toolbar(runtime).set_items(vec![
        ToolbarItem::button("new", "新动作", 72.),
        ToolbarItem::button("old", "原动作", 72.),
    ]);
}
fn assert_real_down(runtime: &mut UiRuntime, point: Point) {
    let id = toolbar(runtime).focus_id();
    assert!(dispatch(runtime, UiEvent::pointer_down(point)).is_none());
    assert_eq!(runtime.focused(), Some(id), "原Down必须实际取得Toolbar焦点");
    assert_eq!(toolbar(runtime).focused_key(), Some("old"));
}
