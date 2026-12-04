//! 原 Runtime 输入、时钟和真实 Shape 顶点联合回归，不直接修改动画进度。
use super::*;
use crate::{LayoutContainer, Padding, Theme, UiRuntime};
use web_time::{Duration, Instant};

fn fixture() -> (UiRuntime, UIRenderContext) {
    let mut inner = LayoutContainer::new(80.0, 50.0).with_padding(Padding::all(4.0));
    inner.add_child(Box::new(Switch::default()));
    let mut outer = LayoutContainer::new(140.0, 90.0).with_padding(Padding::all(12.0));
    outer.add_child(Box::new(inner));
    let runtime = UiRuntime::new(outer);
    let context = UIRenderContext::new_headless(140, 90, Theme::light());
    (runtime, context)
}

fn switch_state(component: &mut dyn Component) -> Option<(bool, f32, Rect)> {
    if let Some(switch) = component.as_any_mut().downcast_mut::<Switch>() {
        return Some((
            switch.config.checked,
            switch.animation_progress,
            switch.transform.local_rect_to_world(switch.local_bounds()),
        ));
    }
    let mut found = None;
    component.visit_children_mut(&mut |child| {
        if let Some(value) = switch_state(child) {
            assert!(found.is_none(), "夹具仅有一个真实开关");
            found = Some(value);
        }
    });
    found
}

fn click(runtime: &mut UiRuntime) {
    let (_, _, bounds) = switch_state(runtime.root_mut()).expect("嵌套 Switch");
    let point = Point::new(
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    );
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_move(point),
        UiEvent::pointer_click(point),
    ] {
        assert!(runtime.dispatch_event(&event).consumed);
    }
}

fn render_handle(runtime: &mut UiRuntime, context: &mut UIRenderContext) -> (f32, f32) {
    context.clear();
    runtime.render(context);
    let shapes = &context.shape_renderer;
    let range = 0..u32::try_from(shapes.geometry_counts().1).expect("小型夹具索引范围");
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    let mut count = 0;
    for (point, color) in shapes
        .indexed_positions_for_test(range.clone())
        .zip(shapes.indexed_colors_for_test(range))
    {
        if color == [1.0; 4] {
            min = min.min(point[0]);
            max = max.max(point[0]);
            count += 1;
        }
    }
    assert!(count > 0, "必须真的生成白色把手三角形");
    assert!(
        (max - min - 18.0).abs() < 0.001,
        "默认 Middle 把手宽 18 DIP"
    );
    (min, max)
}

#[test]
fn runtime_switch_animation_draws_intermediate_and_final_handle_then_stops() {
    let (mut runtime, mut context) = fixture();
    let start = Instant::now();
    runtime.tick(start);
    let left = render_handle(&mut runtime, &mut context);
    click(&mut runtime);

    // 上次 Runtime tick 距离本次点击一分钟，新动画不能直接跳到终点。
    let first = start + Duration::from_secs(60);
    assert!(runtime.tick(first).redraw_requested);
    assert_eq!(switch_state(runtime.root_mut()).unwrap().1, 0.0);
    assert_eq!(render_handle(&mut runtime, &mut context), left);
    assert!(
        runtime
            .tick(first + Duration::from_micros(62_500))
            .redraw_requested
    );
    assert_eq!(switch_state(runtime.root_mut()).unwrap().1, 0.5);
    let middle = render_handle(&mut runtime, &mut context);
    assert!((middle.0 - left.0 - 11.0).abs() < 0.001);
    assert!(
        runtime
            .tick(first + Duration::from_millis(125))
            .redraw_requested
    );
    let (checked, progress, _) = switch_state(runtime.root_mut()).unwrap();
    assert!(checked);
    assert_eq!(progress, 1.0);
    let right = render_handle(&mut runtime, &mut context);
    assert!(
        (right.0 - left.0 - 22.0).abs() < 0.001,
        "44 DIP 轨道的真实两端位置"
    );
    assert!(
        !runtime
            .tick(first + Duration::from_millis(150))
            .redraw_requested
    );
    assert!(
        !runtime
            .tick(first + Duration::from_secs(5))
            .redraw_requested
    );
}

#[test]
fn runtime_switch_animation_reverses_without_jump_and_preserves_monotonic_time() {
    let (mut runtime, mut context) = fixture();
    let start = Instant::now();
    runtime.tick(start);
    let left = render_handle(&mut runtime, &mut context);
    click(&mut runtime);
    runtime.tick(start);
    runtime.tick(start + Duration::from_micros(62_500));
    let middle = render_handle(&mut runtime, &mut context);
    assert_eq!(switch_state(runtime.root_mut()).unwrap().1, 0.5);

    // 原点击建立焦点；键盘反向必须从当前把手位置回走，不能重置到另一端。
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Space))
            .consumed
    );
    assert_eq!(switch_state(runtime.root_mut()).unwrap().1, 0.5);
    runtime.tick(start + Duration::from_millis(50));
    assert_eq!(render_handle(&mut runtime, &mut context), middle);
    runtime.tick(start + Duration::from_micros(93_750));
    assert_eq!(switch_state(runtime.root_mut()).unwrap().1, 0.25);
    runtime.tick(start + Duration::from_millis(125));
    let (checked, progress, _) = switch_state(runtime.root_mut()).unwrap();
    assert!(!checked);
    assert_eq!(progress, 0.0);
    assert_eq!(render_handle(&mut runtime, &mut context), left);
    assert!(
        !runtime
            .tick(start + Duration::from_millis(150))
            .redraw_requested
    );
}
