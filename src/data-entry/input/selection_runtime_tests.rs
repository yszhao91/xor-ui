//! 原Input在真实Runtime中的选区、捕获及真实失焦合同，值始终不变。
use super::*;
use crate::core::{Point, Theme, WindowEvent};
fn root(runtime: &mut crate::UiRuntime) -> &mut Input {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn input_runtime_drag_across_bounds_retains_focus_selection_and_value() {
    let input = Input::with_value("A你BC é")
        .size(240.0, 32.0)
        .position(30.0, 20.0);
    let id = input.id();
    let mut runtime = crate::UiRuntime::new(input);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(320, 100, Theme::light()));
    let start = root(&mut runtime).text_origin_x + root(&mut runtime).grapheme_offsets[1] + 0.1;
    let start = Point::new(30.0 + start, 36.0);
    runtime.dispatch_event(&UiEvent::pointer_click(start));
    assert_eq!(runtime.focused(), Some(id));
    let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
    assert_eq!(down.pointer_capture, Some(id));
    assert_eq!(down.focused, Some(id));
    let outside = Point::new(800.0, 400.0);
    runtime.dispatch_event(&UiEvent::pointer_move(outside));
    assert_eq!(
        root(&mut runtime).selected_text().as_deref(),
        Some("你BC é")
    );
    assert_eq!(root(&mut runtime).value(), "A你BC é");
    let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(id));
    assert_eq!(
        root(&mut runtime).selected_text().as_deref(),
        Some("你BC é")
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(-500.0, 36.0)));
    assert_eq!(
        root(&mut runtime).selected_text().as_deref(),
        Some("你BC é")
    );
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::Blur(crate::core::BlurEvent {
        target_id: Uuid::new_v4().to_string(),
    }));
    assert!(
        runtime.pointer_capture().is_some(),
        "其他组件Blur不能取消当前文本拖选"
    );
    let cancel = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(cancel.pointer_capture.is_none());
    assert!(cancel.focused.is_none());
    assert!(root(&mut runtime).pointer_selection_anchor.is_none());
    assert!(!root(&mut runtime).focused);
    assert_eq!(root(&mut runtime).value(), "A你BC é");
}
#[test]
fn input_own_blur_releases_capture_and_does_not_modify_text() {
    let input = Input::with_value("12345");
    let id = input.id();
    let mut runtime = crate::UiRuntime::new(input);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(240, 64, Theme::light()));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(13.0, 16.0)));
    assert_eq!(runtime.pointer_capture(), Some(id));
    let outcome = runtime.dispatch_event(&UiEvent::Blur(crate::core::BlurEvent {
        target_id: id.to_string(),
    }));
    assert!(outcome.pointer_capture.is_none());
    assert!(root(&mut runtime).pointer_selection_anchor.is_none());
    assert_eq!(root(&mut runtime).value(), "12345");
}
