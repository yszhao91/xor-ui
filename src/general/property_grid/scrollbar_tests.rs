//! 真实运行时验证滚动条能达到末尾且不触发作者属性变更。
use super::*;
use crate::core::Transform2D;

fn grid() -> PropertyGrid {
    PropertyGrid::new(vec![PropertyGridSection::new(
        "material",
        "材质参数",
        (0..40)
            .map(|index| {
                PropertyGridItem::new(
                    format!("value_{index}"),
                    "参数",
                    PropertyGridValue::Number(index as f64),
                )
            })
            .collect(),
    )])
    .size(320.0, 180.0)
    .position(15.0, 35.0)
}

fn root(runtime: &mut crate::UiRuntime) -> &mut PropertyGrid {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<PropertyGrid>()
        .unwrap()
}

#[test]
fn scrollbar_runtime_drag_pages_cancel_and_filter_keep_author_values() {
    let mut runtime = crate::UiRuntime::new(grid());
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    let metrics = root(&mut runtime).scrollbar_metrics().unwrap();
    let x = metrics.thumb.x + 6.0 + 15.0;
    let y = metrics.thumb.y + metrics.thumb.height / 2.0 + 35.0;
    let down = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(x, y)));
    assert!(down.pointer_capture.is_some());
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(x, y + 1000.0)));
    assert_eq!(root(&mut runtime).scroll_offset(), metrics.max_offset);
    let up = runtime.dispatch_event(&UiEvent::pointer_up(Point::new(x, y + 1000.0)));
    assert!(up.pointer_capture.is_none());
    let grid = root(&mut runtime);
    assert!(grid.property_field_rect("value_39").unwrap().bottom() <= 180.0);
    assert!(grid.take_action().is_none());
    assert_eq!(
        grid.value("value_39"),
        Some(&PropertyGridValue::Number(39.0))
    );
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(x, 40.0)));
    assert!(root(&mut runtime).scroll_offset() < metrics.max_offset);
    let thumb = root(&mut runtime).scrollbar_metrics().unwrap().thumb;
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(x, thumb.y + 40.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(root(&mut runtime).scrollbar_drag.is_none());
    root(&mut runtime).set_query("value_39");
    assert!(root(&mut runtime).scrollbar_metrics().is_none());
    assert_eq!(root(&mut runtime).scroll_offset(), 0.0);
}

#[test]
fn scrollbar_gutter_stays_clear_and_tiny_tracks_never_have_negative_travel() {
    let grid = grid();
    let metrics = grid.scrollbar_metrics().unwrap();
    for row in grid.rows() {
        assert!(row.rect.right() < metrics.track.x);
    }
    let tiny = crate::layout::scrollbar::VerticalScrollMetrics::new(
        Rect::new(0.0, 0.0, 12.0, 8.0),
        100.0,
        40.0,
    )
    .unwrap();
    assert_eq!(tiny.thumb.height, 8.0);
    assert_eq!(tiny.offset_after_drag(40.0, 80.0), 40.0);
}
