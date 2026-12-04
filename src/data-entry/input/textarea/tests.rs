//! 通过真实 UiRuntime 验收二维输入，不用修改结果值冒充指针或键盘交互。
use super::*;
use crate::core::{Point, UiRuntime, WheelEvent, WheelType};
fn fixture(text: &str) -> (UiRuntime, UIRenderContext) {
    let mut config = InputConfig::new()
        .value(text)
        .style(StyleProps::new().size(180.0, 76.0).font_size(14.0));
    config.input_type = InputType::Textarea;
    let mut input = Input::new(config);
    input.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(input);
    let mut render = UIRenderContext::new_headless(240, 120, Theme::light());
    runtime.render(&mut render);
    (runtime, render)
}
fn input(runtime: &mut UiRuntime) -> &mut Input {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Input>()
        .unwrap()
}
fn key(runtime: &mut UiRuntime, code: KeyCode, shift: bool, ctrl: bool) {
    let mut event = KeyboardEvent::new(code, KeyboardEventType::Down);
    event.shift = shift;
    event.ctrl = ctrl;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
}
#[test]
fn textarea_actual_pointer_selects_across_lines_and_copies_complete_unicode() {
    let (mut runtime, _render) = fixture("甲乙\n丙丁\n戊己");
    let (start, end) = {
        let state = &input(&mut runtime).textarea;
        (
            Point::new(
                state.viewport.x + state.lines[0].offsets[1],
                state.viewport.y + state.line_height * 0.5,
            ),
            Point::new(
                state.viewport.x + state.lines[1].offsets[1],
                state.viewport.y + state.line_height * 1.5,
            ),
        )
    };
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(start))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(end));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(end))
            .pointer_capture
            .is_none()
    );
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("乙\n丙")
    );
    let result = runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy));
    assert!(
        matches!(&result.clipboard_commands[0],crate::core::ClipboardCommand::Write(text) if text=="乙\n丙")
    );
}
#[test]
fn textarea_keyboard_navigation_and_paste_use_original_grapheme_owner() {
    let (mut runtime, mut render) = fixture("hello\nworld");
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(14.0, 12.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(14.0, 12.0)));
    key(&mut runtime, KeyCode::End, false, true);
    key(&mut runtime, KeyCode::Up, false, false);
    key(&mut runtime, KeyCode::Home, false, false);
    key(&mut runtime, KeyCode::End, true, false);
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("hello")
    );
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("甲\n乙".into())));
    runtime.render(&mut render);
    assert_eq!(input(&mut runtime).value(), "甲\n乙\nworld");
    assert_eq!(input(&mut runtime).textarea.lines.len(), 3);
    let caret = input(&mut runtime).get_cursor_rect(&render);
    assert!(caret.y > input(&mut runtime).textarea.viewport.y);
    assert!(caret.bottom() <= 76.0);
}
#[test]
fn textarea_focused_wheel_preserves_scroll_and_native_scrollbar_capture() {
    let (mut runtime, mut render) = fixture(&"每行实际文本\n".repeat(40));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(16.0, 12.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(16.0, 12.0)));
    key(&mut runtime, KeyCode::End, false, true);
    runtime.render(&mut render);
    let before = input(&mut runtime).textarea.scroll_y;
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 1.0,
        wheel_type: WheelType::Line,
        position: Point::new(20.0, 20.0),
    }));
    runtime.render(&mut render);
    let after = input(&mut runtime).textarea.scroll_y;
    assert!(after < before, "滚离底部后不能被绘制抢回光标");
    let thumb = input(&mut runtime).textarea_scrollbar().unwrap().thumb;
    let point = Point::new(thumb.x + 2.0, thumb.y + 2.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(point.x, point.y - 10.0)));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(point))
            .pointer_capture
            .is_none()
    );
}
#[test]
fn textarea_first_unpainted_pointer_and_safe_range_keep_combined_graphemes() {
    let mut config = InputConfig::new()
        .value("中文👨‍👩‍👦\n下一行")
        .style(StyleProps::new().size(180.0, 80.0));
    config.input_type = InputType::Textarea;
    let mut control = Input::new(config);
    control.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(control);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(14.0, 40.0)));
    assert!(input(&mut runtime).caret_grapheme_index() >= 4);
    input(&mut runtime)
        .replace_grapheme_range(2, 3, "📷")
        .unwrap();
    assert_eq!(input(&mut runtime).value(), "中文📷\n下一行");
    let before = input(&mut runtime).value().to_string();
    assert!(
        input(&mut runtime)
            .replace_grapheme_range(100, 101, "坏值")
            .is_err()
    );
    assert_eq!(input(&mut runtime).value(), before);
}
