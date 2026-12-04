//! Tab 仅负责普通/Shift 焦点导航；命令修饰键的 Tab 留给宿主快捷键。
use super::*;
use crate::{Input, InputGroup, KeyboardEvent};

#[test]
fn command_tab_chords_do_not_move_text_focus_or_consume_host_shortcuts() {
    let first_input = Input::default();
    let second_input = Input::default();
    let first = first_input.id();
    let second = second_input.id();
    let mut group = InputGroup::new();
    group.add_input(first_input);
    group.add_input(second_input);
    let mut runtime = UiRuntime::new(group);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(first));
    for shift in [false, true] {
        for (ctrl, alt, meta) in [
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let result = runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
                key: KeyCode::Tab,
                event_type: KeyboardEventType::Down,
                ctrl,
                alt,
                meta,
                shift,
                repeat: false,
            }));
            assert_eq!(result.focused, Some(first));
            assert!(!result.consumed);
        }
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(second));
}
