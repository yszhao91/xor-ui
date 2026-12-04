//! 通过原 Runtime 的 Down/Up/Click 检查同一绘制路径的命中。
use std::sync::{Arc, Mutex};
use xor_ui::{
    Canvas, CanvasConfig, CanvasFillRule, CanvasInteractionEvent, CanvasPaint, CanvasPath,
    CanvasPointerPhase, Point, Theme, Transform2D, UIRenderContext, UiEvent, UiRuntime,
};

#[test]
fn svg_fill_nonzero_cancels_opposite_contours_in_original_runtime() {
    let mut canvas = canvas();
    let context = canvas.context_2d_mut();
    rectangle(
        context,
        &[[10.0, 10.0], [90.0, 10.0], [90.0, 90.0], [10.0, 90.0]],
        true,
    );
    rectangle(
        context,
        &[[30.0, 30.0], [30.0, 70.0], [70.0, 70.0], [70.0, 30.0]],
        true,
    );
    context.fill(CanvasFillRule::NonZero);
    context.add_hit_region("original-shape", CanvasFillRule::NonZero);
    let (mut runtime, events) = runtime(canvas);
    click(&mut runtime, Point::new(20.0, 50.0));
    assert_hit(&events, Some("original-shape"));
    click(&mut runtime, Point::new(50.0, 50.0));
    assert_hit(&events, None);
    assert_eq!(runtime.pointer_capture(), None);
}

#[test]
fn svg_fill_open_contour_is_drawn_and_hit_without_closing_its_stroke() {
    let mut canvas = canvas();
    let context = canvas.context_2d_mut();
    rectangle(
        context,
        &[[10.0, 10.0], [90.0, 10.0], [90.0, 90.0], [10.0, 90.0]],
        false,
    );
    context.fill(CanvasFillRule::EvenOdd);
    context.add_hit_region("original-shape", CanvasFillRule::EvenOdd);
    let (mut runtime, events) = runtime(canvas);
    click(&mut runtime, Point::new(50.0, 50.0));
    assert_hit(&events, Some("original-shape"));
    let mut path = CanvasPath::new();
    path.move_to(10.0, 10.0);
    path.line_to(90.0, 10.0);
    path.line_to(90.0, 90.0);
    path.line_to(10.0, 90.0);
    assert!(!path.subpaths()[0].closed, "填充不能修改原描边的开放身份");
    assert!(path.contains(
        Point::new(50.0, 50.0),
        Transform2D::identity(),
        CanvasFillRule::EvenOdd
    ));
    assert!(!path.subpaths()[0].closed);
}

#[test]
fn svg_fill_geometric_outline_is_included_and_empty_path_is_not() {
    let mut path = CanvasPath::new();
    assert!(!path.contains(
        Point::new(0.0, 0.0),
        Transform2D::identity(),
        CanvasFillRule::NonZero
    ));
    path.move_to(10.0, 10.0);
    path.line_to(90.0, 10.0);
    path.line_to(90.0, 90.0);
    path.line_to(10.0, 90.0);
    path.close_path();
    for rule in [CanvasFillRule::NonZero, CanvasFillRule::EvenOdd] {
        for point in [
            Point::new(90.0, 50.0),
            Point::new(50.0, 90.0),
            Point::new(90.0, 90.0),
        ] {
            assert!(
                path.contains(point, Transform2D::identity(), rule),
                "原零宽轮廓必须属于填充: {rule:?} {point:?}"
            );
        }
    }
}

fn canvas() -> Canvas {
    let mut canvas = Canvas::new(CanvasConfig::new(120.0, 110.0).with_placeholder(false));
    canvas
        .context_2d_mut()
        .set_fill_style(CanvasPaint::solid([1.0, 0.0, 0.0, 1.0]));
    canvas
}
fn rectangle(context: &mut xor_ui::Canvas2DContext, points: &[[f32; 2]], closed: bool) {
    context.move_to(points[0][0], points[0][1]);
    for point in &points[1..] {
        context.line_to(point[0], point[1]);
    }
    if closed {
        context.close_path();
    }
}
type Events = Arc<Mutex<Vec<CanvasInteractionEvent>>>;
fn runtime(mut canvas: Canvas) -> (UiRuntime, Events) {
    assert_eq!(canvas.context_2d().stats().commands, 1);
    assert_eq!(canvas.context_2d().stats().hit_regions, 1);
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&events);
    canvas.set_interaction_fn(Box::new(move |event| {
        sink.lock().expect("事件").push(event)
    }));
    let mut runtime = UiRuntime::new(canvas);
    let mut render = UIRenderContext::new_headless(120, 110, Theme::light());
    runtime.render(&mut render);
    assert!(
        render.shape_renderer.geometry_counts().1 > 0,
        "原显示列表必须真正生成填充索引"
    );
    runtime.synchronize();
    (runtime, events)
}
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        let outcome = runtime.dispatch_event(&event);
        assert!(outcome.application_actions.is_empty());
        assert!(outcome.clipboard_commands.is_empty());
    }
}
fn assert_hit(events: &Events, expected: Option<&str>) {
    let events = events.lock().expect("事件");
    let actual = events
        .iter()
        .rev()
        .find_map(|event| match event {
            CanvasInteractionEvent::Pointer {
                pointer,
                hit_region,
                inside: true,
                ..
            } if pointer.phase == CanvasPointerPhase::Click => Some(hit_region.as_deref()),
            _ => None,
        })
        .expect("必须抵达原 Canvas Click，不能用未派发冒充无命中");
    assert_eq!(actual, expected);
}
