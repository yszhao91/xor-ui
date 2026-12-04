//! 真实 Input/Runtime 的原生事件顺序合同；不是把专用选区接口直接当作交互验收。
use super::*;
use crate::core::{Theme, UiRuntime, WindowEvent};

fn input(runtime: &mut UiRuntime) -> &mut Input {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn runtime(config: InputConfig, size: (f32, f32)) -> UiRuntime {
    let mut runtime = UiRuntime::new(Input::new(config).size(size.0, size.1));
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(400, 180, Theme::light()));
    runtime
}

fn point(runtime: &mut UiRuntime, index: usize) -> Point {
    let input = input(runtime);
    if input.config.input_type == InputType::Textarea {
        let caret = input.textarea.caret_local(index);
        Point::new(caret.x + 0.1, caret.y + caret.height * 0.5)
    } else {
        Point::new(
            input.text_origin_x + input.grapheme_offsets[index] + 0.1,
            16.0,
        )
    }
}

fn click(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    // Winit 适配器点击释放为 Click，而不是额外 Up + Click。
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}

#[test]
fn native_event_sequence_selects_word_then_line_without_editing_or_focus_loss() {
    let mut runtime = runtime(InputConfig::new().value("alpha beta"), (280.0, 32.0));
    let p = point(&mut runtime, 2);
    click(&mut runtime, p);
    assert!(input(&mut runtime).selection().is_none());
    click(&mut runtime, p);
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("alpha")
    );
    assert!(runtime.pointer_capture().is_none());
    click(&mut runtime, p);
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("alpha beta")
    );
    assert_eq!(runtime.focused(), Some(input(&mut runtime).id()));
    assert!(
        !input(&mut runtime).can_undo_text(),
        "选择不生成文档或文本编辑历史"
    );
    assert_eq!(input(&mut runtime).value(), "alpha beta");
}

#[test]
fn double_click_drag_extends_and_reverses_by_complete_words_then_releases() {
    let mut runtime = runtime(InputConfig::new().value("alpha beta gamma"), (320.0, 32.0));
    let middle = point(&mut runtime, 8);
    let last = point(&mut runtime, 14);
    let first = point(&mut runtime, 1);
    click(&mut runtime, middle);
    runtime.dispatch_event(&UiEvent::pointer_down(middle));
    assert_eq!(input(&mut runtime).selected_text().as_deref(), Some("beta"));
    runtime.dispatch_event(&UiEvent::pointer_move(last));
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("beta gamma")
    );
    runtime.dispatch_event(&UiEvent::pointer_move(first));
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("alpha beta")
    );
    runtime.dispatch_event(&UiEvent::pointer_up(first));
    runtime.dispatch_event(&UiEvent::pointer_click(first));
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("alpha beta")
    );
    assert!(runtime.pointer_capture().is_none());
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(runtime.focused().is_none());
    assert!(input(&mut runtime).click_selection.last.is_none());
}

#[test]
fn triple_click_selects_logical_line_across_visual_wraps_and_binding_resets_series() {
    let text = "first\nélan beta gamma delta epsilon\nlast";
    let mut runtime = runtime(
        InputConfig {
            input_type: InputType::Textarea,
            ..InputConfig::new().value(text)
        },
        (130.0, 150.0),
    );
    let p = point(&mut runtime, 7);
    click(&mut runtime, p);
    click(&mut runtime, p);
    assert_eq!(input(&mut runtime).selected_text().as_deref(), Some("élan"));
    click(&mut runtime, p);
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("élan beta gamma delta epsilon\n")
    );
    input(&mut runtime).set_value("new value");
    assert!(input(&mut runtime).click_selection.last.is_none());
    assert!(input(&mut runtime).selection().is_none());
}

#[test]
fn explicit_double_click_respects_unicode_read_only_and_password_copy_isolation() {
    let mut runtime = runtime(
        InputConfig::new().value("élan 👨‍👩‍👧‍👦.xyz").read_only(true),
        (320.0, 32.0),
    );
    let p = point(&mut runtime, 5);
    runtime.dispatch_event(&UiEvent::pointer_double_click(p));
    assert_eq!(input(&mut runtime).selected_text().as_deref(), Some("👨‍👩‍👧‍👦"));
    runtime.dispatch_event(&UiEvent::Text(crate::core::TextEvent::new("replace")));
    assert_eq!(input(&mut runtime).value(), "élan 👨‍👩‍👧‍👦.xyz");
    let copied = runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy));
    assert_eq!(
        copied.clipboard_commands,
        vec![crate::core::ClipboardCommand::Write("👨‍👩‍👧‍👦".into())]
    );

    let mut password = self::runtime(
        InputConfig {
            input_type: InputType::Password,
            ..InputConfig::new().value("fake.secret")
        },
        (240.0, 32.0),
    );
    let p = point(&mut password, 2);
    password.dispatch_event(&UiEvent::pointer_double_click(p));
    assert_eq!(input(&mut password).selection(), Some((0, 11)));
    assert!(
        password
            .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
            .clipboard_commands
            .is_empty()
    );
}

#[test]
fn click_sequence_is_bounded_by_time_distance_and_keyboard_break() {
    let mut tracker = ClickSelection::default();
    let now = Instant::now();
    let p = Point::new(10.0, 10.0);
    assert_eq!(tracker.begin(p, now, false), 1);
    assert_eq!(tracker.begin(p, now + Duration::from_millis(100), false), 2);
    assert_eq!(tracker.begin(p, now + Duration::from_millis(200), false), 3);
    assert_eq!(tracker.begin(p, now + Duration::from_millis(300), false), 1);
    assert_eq!(tracker.begin(p, now + Duration::from_secs(2), false), 1);
    assert_eq!(
        tracker.begin(
            Point::new(50.0, 10.0),
            now + Duration::from_millis(2100),
            false
        ),
        1
    );
    tracker.break_series();
    assert_eq!(
        tracker.begin(
            Point::new(50.0, 10.0),
            now + Duration::from_millis(2200),
            false
        ),
        1
    );
}

#[test]
fn ranges_keep_combining_clusters_crlf_empty_lines_and_end_of_text_intact() {
    let text = split_graphemes("élan 👨‍👩‍👧‍👦.xyz");
    assert_eq!(ranges::word(&text, 1), (0, 4));
    assert_eq!(ranges::word(&text, 5), (5, 6));
    let text = split_graphemes("a\r\nb\n");
    assert_eq!(ranges::line(&text, 1), (0, 2));
    assert_eq!(ranges::line(&text, 2), (2, 4));
    assert_eq!(ranges::line(&text, 4), (4, 4));
    assert_eq!(ranges::word(&[], 0), (0, 0));
}
