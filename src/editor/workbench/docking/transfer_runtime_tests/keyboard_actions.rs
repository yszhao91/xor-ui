//! 原 Chat 动作的键盘合同；只从真实控件语义和 Runtime Tab 遍历取得焦点。
use super::*;
use crate::{ComponentId, KeyCode, KeyboardEvent, KeyboardEventType, UiEvent, UiRuntime};
mod effects;
mod lifecycle;
mod navigation;
use effects::*;
use navigation::*;

const KEY: &str = "chat:one";

#[derive(Clone, Copy, Debug)]
enum Action {
    New,
    Settings,
    More,
    Send,
    Stop,
}

#[test]
fn ai_keyboard_actions_settings_tab_enter_space_once() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut runtime = ready(false);
        focus_action(&mut runtime, Action::Settings);
        assert_one_activation(&mut runtime, Action::Settings, key);
    }
}

#[test]
fn ai_keyboard_actions_new_session_tab_keeps_original_view_and_draft() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut runtime = ready(false);
        let draft = snapshot(&mut runtime, KEY).draft;
        focus_action(&mut runtime, Action::New);
        let effect = assert_one_activation(&mut runtime, Action::New, key);
        let payload = effect.inner_payload("ai/new_session");
        assert_eq!(payload["draft"], draft);
        assert_eq!(snapshot(&mut runtime, KEY).draft, draft);
    }
}

#[test]
fn ai_keyboard_actions_more_tab_opens_original_source_menu_once() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut runtime = ready(false);
        focus_action(&mut runtime, Action::More);
        let first = dispatch_key(&mut runtime, key, false, true);
        first.assert_silent();
        assert!(wb(&mut runtime).context_menu.is_open());
        assert!(matches!(
            wb(&mut runtime).context_target.as_ref(),
            Some(context::WorkbenchContextTarget::Panel(id)) if id == KEY
        ));
        // 打开菜单后的同一次长按也不能顺带激活第一个菜单项。
        dispatch_key(&mut runtime, key, true, true).assert_silent();
        dispatch_key(&mut runtime, key, false, false).assert_silent();
        assert!(wb(&mut runtime).context_menu.is_open());
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        assert!(!wb(&mut runtime).context_menu.is_open());
    }
}

#[test]
fn ai_keyboard_actions_send_stop_tab_once_and_disabled_cannot_activate() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut runtime = ready(false);
        let draft = snapshot(&mut runtime, KEY).draft;
        focus_action(&mut runtime, Action::Send);
        let effect = assert_one_activation(&mut runtime, Action::Send, key);
        assert_eq!(effect.inner_payload("ai/submit")["prompt"], draft.trim());
        assert!(snapshot(&mut runtime, KEY).draft.is_empty());
        // 原 submit 清空原 Input 后，继续按键不能再提交空草稿。
        dispatch_key(&mut runtime, key, false, true).assert_silent();
        dispatch_key(&mut runtime, key, false, false).assert_silent();

        let mut busy = ready(true);
        focus_action(&mut busy, Action::Stop);
        assert_one_activation(&mut busy, Action::Stop, key);
        wb(&mut busy).with_state(|s| s.chat_editors.get_mut(KEY).unwrap().model.busy = false);
        busy.synchronize();
        render(&mut busy);
        // 取消按钮消失时不能把原 roving 候选静默改成 Send。
        dispatch_key(&mut busy, key, false, true).assert_silent();
        dispatch_key(&mut busy, key, false, false).assert_silent();
    }
}

fn ready(busy: bool) -> UiRuntime {
    let mut runtime = fixture();
    wb(&mut runtime).with_state(|s| s.chat_editors.get_mut(KEY).unwrap().model.busy = busy);
    assert!(wb(&mut runtime).show_panel_raw(KEY));
    runtime.synchronize();
    render(&mut runtime);
    wb(&mut runtime).take_host_commands();
    runtime
}

mod gesture_source_tests;
