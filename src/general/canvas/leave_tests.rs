//! 原UiRuntime离开生命周期必须发明确观察，保留按键捕获和真实坐标。
use super::*;
use crate::core::{Point, PointerButton, PointerPhase, Theme, UIRenderContext, UiEvent, UiRuntime};
use std::sync::{Arc, Mutex};

#[test]
fn canvas_runtime_leave_clears_hover_once_without_releasing_drag_or_inventing_coordinates() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&events);
    let mut canvas = Canvas::new(CanvasConfig::new(200., 100.));
    canvas.set_interaction_fn(Box::new(move |event| captured.lock().unwrap().push(event)));
    let mut runtime = UiRuntime::new(canvas);
    let mut render = UIRenderContext::new_headless(240, 140, Theme::light());
    runtime.render(&mut render);
    let actual = Point::new(120., 60.);
    runtime.dispatch_event(&UiEvent::pointer_move(actual));
    runtime.dispatch_event(&UiEvent::pointer(
        actual,
        PointerButton::Left,
        PointerPhase::Down,
    ));
    runtime.render(&mut render);
    let left = runtime.dispatch_event(&UiEvent::pointer_leave());
    assert!(left.redraw_requested);
    {
        let events = events.lock().unwrap();
        assert_eq!(events.len(), 3);
        let CanvasInteractionEvent::Pointer {
            pointer,
            button,
            hit_region,
            inside,
        } = &events[2]
        else {
            panic!("明确Leave");
        };
        assert_eq!(pointer.phase, CanvasPointerPhase::Leave);
        assert_eq!(pointer.world_position, actual);
        assert_eq!(pointer.local_position, actual);
        assert_eq!(*button, None);
        assert!(hit_region.is_none() && !inside);
    }
    runtime.dispatch_event(&UiEvent::pointer_leave());
    assert_eq!(events.lock().unwrap().len(), 3, "重复清理幂等");
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(130., 65.)));
    let events = events.lock().unwrap();
    assert!(
        matches!(
            events.last(),
            Some(CanvasInteractionEvent::Pointer {
                pointer: CanvasPointerEvent {
                    phase: CanvasPointerPhase::Move,
                    ..
                },
                button: Some(PointerButton::Left),
                ..
            })
        ),
        "Leave不是Up，原捕获继续"
    );
}
