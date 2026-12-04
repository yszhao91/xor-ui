//! 组件/对象弹窗实际运行时验证：第六项之后可访问、键盘跟随、搜索夹取。
use super::*;
use crate::core::{Point, Transform2D};
fn root(runtime: &mut crate::UiRuntime) -> &mut WorkbenchPicker {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn picker_runtime_drag_last_candidate_search_and_keyboard_remain_consistent() {
    let mut picker = WorkbenchPicker::new();
    picker.set_size(900.0, 700.0);
    picker.open(
        WorkbenchPickerKind::AddComponent,
        "组件",
        (0..40)
            .map(|i| EditorCatalogItem::new(i.to_string(), format!("Item {i}"), "test"))
            .collect(),
    );
    let mut runtime = crate::UiRuntime::new(picker);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    let metrics = root(&mut runtime).scrollbar_metrics().unwrap();
    let point = Point::new(metrics.thumb.x + 5.0, metrics.thumb.y + 10.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        point.x,
        point.y + 2000.0,
    )));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(Point::new(point.x, point.y + 2000.0)))
            .pointer_capture
            .is_none()
    );
    let (item, rect) = root(&mut runtime).row_rects().last().copied().unwrap();
    assert_eq!(item, 39);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + 20.0,
        rect.y + 20.0,
    )));
    assert_eq!(root(&mut runtime).selected, 39);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Up));
    assert_eq!(root(&mut runtime).selected, 38);
    for _ in 0..38 {
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Up));
    }
    assert_eq!(root(&mut runtime).scroll_row, 0);
    // 已打开弹窗已有搜索焦点时，按下滑块也不能被自动 Blur 取消。
    runtime.synchronize();
    let metrics = root(&mut runtime).scrollbar_metrics().unwrap();
    let repeat = Point::new(metrics.thumb.x + 5.0, metrics.thumb.y + 10.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(repeat))
            .pointer_capture
            .is_some()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(repeat))
            .pointer_capture
            .is_none()
    );
    root(&mut runtime).search.set_value("Item 39");
    root(&mut runtime).rebuild_visible();
    assert_eq!(root(&mut runtime).visible, vec![39]);
    assert!(root(&mut runtime).scrollbar_metrics().is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(root(&mut runtime).take_result().unwrap().item_id, "39");
}
