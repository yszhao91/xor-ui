//! 只验原 Runtime 应用动作及原宿主队列；不执行网络、设置窗口或新的命令服务。
use super::*;

pub(super) struct Effect {
    actions: Vec<crate::ApplicationAction>,
    commands: Vec<EditorWorkbenchCommand>,
}

impl Effect {
    pub(super) fn assert_silent(&self) {
        assert!(self.actions.is_empty(), "意外应用动作: {:?}", self.actions);
        assert!(
            self.commands.is_empty(),
            "意外原宿主命令: {:?}",
            self.commands
        );
    }
    pub(super) fn inner_payload(&self, expected: &str) -> serde_json::Value {
        assert_eq!(self.commands.len(), 1);
        assert_eq!(self.commands[0].key, "ai/editor_command");
        let wrapper: serde_json::Value =
            serde_json::from_str(self.commands[0].payload.as_deref().expect("原视图包装")).unwrap();
        assert_eq!(wrapper["view_id"], KEY, "不能误投默认助手或另一 Chat");
        assert_eq!(wrapper["key"], expected);
        wrapper["payload"]
            .as_str()
            .map_or(serde_json::Value::Null, |payload| {
                serde_json::from_str(payload).expect("原命令结构化参数")
            })
    }
    fn assert_action(&self, action: Action) {
        if matches!(action, Action::Settings) {
            assert!(self.commands.is_empty());
            assert_eq!(self.actions.len(), 1, "设置必须且只进入原设置动作一次");
            assert_eq!(self.actions[0].name, crate::EDITOR_SETTINGS_OPEN_ACTION);
            return;
        }
        assert!(self.actions.is_empty());
        let key = match action {
            Action::New => "ai/new_session",
            Action::Send => "ai/submit",
            Action::Stop => "ai/cancel",
            _ => panic!("More 由原菜单合同独立检查"),
        };
        self.inner_payload(key);
    }
}

pub(super) fn dispatch_key(
    runtime: &mut UiRuntime,
    key: KeyCode,
    repeat: bool,
    down: bool,
) -> Effect {
    let mut event = KeyboardEvent::new(
        key,
        if down {
            KeyboardEventType::Down
        } else {
            KeyboardEventType::Up
        },
    );
    event.repeat = repeat;
    let outcome = runtime.dispatch_event(&UiEvent::Keyboard(event));
    Effect {
        actions: outcome.application_actions,
        commands: wb(runtime).take_host_commands(),
    }
}

pub(super) fn assert_one_activation(
    runtime: &mut UiRuntime,
    action: Action,
    key: KeyCode,
) -> Effect {
    let first = dispatch_key(runtime, key, false, true);
    first.assert_action(action);
    dispatch_key(runtime, key, true, true).assert_silent();
    dispatch_key(runtime, key, false, false).assert_silent();
    first
}
