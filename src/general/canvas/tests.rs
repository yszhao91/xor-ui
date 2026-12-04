use std::sync::{Arc, Mutex};

use crate::core::{
    Component, EventCtx, EventPropagation, Point, PointerButton, PointerPhase, Rect, Theme,
    Transform2D, UIRenderContext, UiEvent,
};

use super::*;

#[test]
fn canvas_reports_physical_viewport() {
    let mut canvas = Canvas::new(
        CanvasConfig::new(320.0, 180.0)
            .with_id("game")
            .with_profile(CanvasRenderProfile::Game)
            .with_scale_factor(1.5),
    );
    canvas.transform_mut().set_position(10.0, 20.0);
    canvas.update_transform(&Transform2D::identity());
    let viewport = canvas.viewport();
    assert_eq!(viewport.pixel_width, 480);
    assert_eq!(viewport.pixel_height, 270);
    assert!((viewport.world_rect.x - 10.0).abs() <= 0.01);
    assert!((viewport.world_rect.y - 20.0).abs() <= 0.01);
}

#[test]
fn canvas_emits_external_render_request() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&requests);
    let mut canvas = Canvas::new(
        CanvasConfig::new(300.0, 200.0)
            .with_id("cad")
            .with_profile(CanvasRenderProfile::Cad)
            .with_msaa(4)
            .with_scale_factor(2.0),
    );
    canvas.set_viewport_fn(Box::new(move |request| {
        captured.lock().expect("requests").push(request);
    }));
    canvas.transform_mut().set_position(90.0, 70.0);
    let mut ctx = UIRenderContext::new_headless(640, 480, Theme::light());
    canvas.render(&mut ctx);
    let requests = requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].viewport.pixel_width, 600);
    assert_eq!(requests[0].viewport.world_rect.x, 90.0);
    assert_eq!(requests[0].viewport.world_rect.y, 70.0);
    assert_eq!(requests[0].sample_count, 4);
    assert!(
        ctx.external_shape_break.is_some_and(|index| index > 0),
        "占位背景必须在外部场景之前，Canvas 覆盖层必须在其后"
    );
}

#[test]
fn canvas_pointer_uses_the_rendered_viewport_coordinate_contract() {
    let mut canvas = Canvas::new(CanvasConfig::new(400.0, 200.0));
    canvas.transform_mut().set_position(100.0, 50.0);
    let mut render = UIRenderContext::new_headless(800, 600, Theme::light());
    canvas.render(&mut render);

    canvas.handle_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_move(Point::new(300.0, 150.0)),
    );

    let pointer = canvas.last_pointer_event().expect("pointer");
    assert!((pointer.normalized_position.x - 0.5).abs() <= 0.001);
    assert!((pointer.normalized_position.y - 0.5).abs() <= 0.001);
}

#[test]
fn canvas_pointer_events_are_normalized_and_hit_tested() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&events);
    let mut canvas = Canvas::new(CanvasConfig::new(200.0, 100.0));
    canvas
        .context_2d_mut()
        .rect(Rect::new(20.0, 10.0, 80.0, 60.0));
    canvas
        .context_2d_mut()
        .add_hit_region("selection", CanvasFillRule::NonZero);
    canvas.set_interaction_fn(Box::new(move |event| {
        captured.lock().expect("events").push(event);
    }));
    canvas.transform_mut().set_position(50.0, 25.0);
    canvas.update_transform(&Transform2D::identity());

    let result = canvas.handle_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_click(Point::new(100.0, 65.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    let pointer = canvas.last_pointer_event().expect("pointer");
    assert!((pointer.normalized_position.x - 0.25).abs() <= 0.01);
    assert!((pointer.normalized_position.y - 0.40).abs() <= 0.01);
    assert_eq!(canvas.last_hit_region(), Some("selection"));
}

#[test]
fn canvas_preserves_drag_button_and_releases_capture_on_click() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&events);
    let mut canvas = Canvas::new(CanvasConfig::new(200.0, 100.0));
    canvas.set_interaction_fn(Box::new(move |event| {
        captured.lock().expect("events").push(event);
    }));
    let mut ctx = EventCtx::default();

    canvas.handle_event(
        &mut ctx,
        &UiEvent::pointer(
            Point::new(50.0, 40.0),
            PointerButton::Right,
            PointerPhase::Down,
        ),
    );
    canvas.handle_event(&mut ctx, &UiEvent::pointer_move(Point::new(70.0, 45.0)));
    canvas.handle_event(
        &mut ctx,
        &UiEvent::pointer(
            Point::new(70.0, 45.0),
            PointerButton::Right,
            PointerPhase::Click,
        ),
    );

    let recorded = events.lock().expect("events");
    assert!(matches!(
        &recorded[1],
        CanvasInteractionEvent::Pointer {
            button: Some(PointerButton::Right),
            ..
        }
    ));
    assert!(matches!(
        &recorded[2],
        CanvasInteractionEvent::Pointer {
            button: Some(PointerButton::Right),
            ..
        }
    ));
    drop(recorded);

    canvas.handle_event(&mut ctx, &UiEvent::pointer_move(Point::new(80.0, 50.0)));
    let recorded = events.lock().expect("events");
    assert!(matches!(
        recorded.last(),
        Some(CanvasInteractionEvent::Pointer { button: None, .. })
    ));
}

#[test]
fn canvas_replays_gradient_path_text_and_stroke() {
    let mut canvas = Canvas::new(
        CanvasConfig::new(240.0, 140.0)
            .with_placeholder(false)
            .with_2d_commands(true),
    );
    let context = canvas.context_2d_mut();
    let mut gradient = CanvasPaint::linear_gradient(Point::new(0.0, 0.0), Point::new(120.0, 0.0));
    gradient.add_color_stop(0.0, [0.0, 0.4, 1.0, 1.0]);
    gradient.add_color_stop(1.0, [0.4, 1.0, 0.7, 1.0]);
    context.set_fill_style(gradient);
    context.fill_rect(Rect::new(10.0, 10.0, 120.0, 60.0));
    context.set_stroke_style(CanvasPaint::solid([1.0, 1.0, 1.0, 1.0]));
    context.set_line_width(3.0);
    context.begin_path();
    context.move_to(10.0, 90.0);
    context.bezier_curve_to(
        Point::new(50.0, 40.0),
        Point::new(110.0, 130.0),
        Point::new(160.0, 90.0),
    );
    context.stroke();
    context.fill_text("Canvas", Point::new(16.0, 42.0));

    let mut ctx = UIRenderContext::new_headless(320, 240, Theme::light());
    canvas.render(&mut ctx);
    let (vertices, indices) = ctx.shape_renderer.geometry_counts();
    assert!(vertices > 12);
    assert!(indices > 12);
    assert_eq!(canvas.context_2d().stats().commands, 3);
}

#[test]
fn canvas_draw_callback_can_update_persistent_display_list() {
    let mut canvas = Canvas::new(
        CanvasConfig::new(120.0, 80.0)
            .with_placeholder(false)
            .with_2d_commands(true),
    );
    canvas.set_draw_fn(Box::new(|context| {
        if context.stats().commands == 0 {
            context.set_fill_style(CanvasPaint::solid([0.2, 0.6, 1.0, 1.0]));
            context.fill_rect(Rect::new(4.0, 4.0, 40.0, 20.0));
        }
    }));
    let mut ctx = UIRenderContext::new_headless(160, 100, Theme::light());
    canvas.render(&mut ctx);
    canvas.render(&mut ctx);
    assert_eq!(canvas.context_2d().stats().commands, 1);
}

#[test]
fn canvas_move_reports_delta_and_skips_stable_hover_redraw() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&events);
    let mut canvas = Canvas::new(CanvasConfig::new(200.0, 100.0).redraw_on_hover(false));
    canvas.set_event_fn(Box::new(move |event| {
        captured.lock().expect("events").push(event);
    }));
    let mut runtime = crate::core::UiRuntime::new(canvas);
    let mut render_context = UIRenderContext::new_headless(240, 140, Theme::light());
    runtime.render(&mut render_context);

    let first = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(20.0, 20.0)));
    assert!(first.redraw_requested, "进入 Canvas 时需要更新悬停状态");
    runtime.render(&mut render_context);
    let second = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(34.0, 26.0)));
    assert!(
        !second.redraw_requested,
        "未拖拽且命中区域不变时不应逐像素重绘"
    );

    let events = events.lock().expect("events");
    assert_eq!(events.len(), 2);
    assert_eq!(events[1].delta, Point::new(14.0, 6.0));
}
