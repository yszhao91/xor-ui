//! 原容器、原焦点链与原Enter发送合同；不虚构手绘动作的焦点ID。
use super::super::fixture::{bounds_for, root};
use super::{cases::cases, fixture::*};
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, UiEvent, UiRuntime};
fn scoped_command(runtime: &mut UiRuntime, key: &str) -> serde_json::Value {
    let commands = root(runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "ai/editor_command");
    let value: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(value["view_id"], KEY);
    assert_eq!(value["key"], key);
    value
}
#[test]
fn ai_representative_runtime_three_real_regions_keep_original_author_and_positive_geometry() {
    for case in cases() {
        let (mut runtime, _ctx, _theme) = fixture(case);
        let panel = bounds_for(&mut runtime, KEY);
        let input = root(&mut runtime).read_state(|s| s.chat_editors[KEY].input.size);
        assert!(input.0 > 0. && input.0 < panel.width && input.1 > 0.);
        assert!(root(&mut runtime).read_state(|s| s.chat_editors[KEY].input.value() == "原草稿"));
    }
}
#[test]
fn ai_representative_runtime_original_tab_focus_and_enter_keep_view_scoped_command() {
    for index in [0, 4, 8] {
        let (mut runtime, _ctx, _theme) = fixture(cases()[index]);
        let before = identity(&mut runtime);
        for _ in 0..128 {
            if runtime.focused() == Some(before.1) {
                break;
            }
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
        }
        assert_eq!(
            runtime.focused(),
            Some(before.1),
            "原Tab链必须抵达真实Input"
        );
        runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("键盘验证")));
        runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::Enter,
            event_type: KeyboardEventType::Down,
            shift: true,
            ctrl: false,
            alt: false,
            meta: false,
            repeat: false,
        }));
        assert!(
            root(&mut runtime).take_host_commands().is_empty(),
            "Shift+Enter不提交"
        );
        runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::N,
            event_type: KeyboardEventType::Down,
            shift: false,
            ctrl: true,
            alt: false,
            meta: false,
            repeat: false,
        }));
        let new_session = scoped_command(&mut runtime, "ai/new_session");
        let payload: serde_json::Value =
            serde_json::from_str(new_session["payload"].as_str().unwrap()).unwrap();
        assert!(payload["draft"].as_str().unwrap().contains("键盘验证"));
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        scoped_command(&mut runtime, "ai/submit");
        assert_eq!(identity(&mut runtime), before);
        assert!(root(&mut runtime).read_state(|s| s.chat_editors[KEY].input.value().is_empty()));
    }
}
