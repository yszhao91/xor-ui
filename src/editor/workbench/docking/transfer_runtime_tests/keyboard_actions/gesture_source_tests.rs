//! 原Runtime两项来源变更反例；按下从原Toolbar几何和FocusManager实证，不写私有手势状态。
use super::*;

fn action_point(runtime: &mut UiRuntime, submit: bool, key: &str) -> (crate::Point, ComponentId) {
    wb(runtime).read_state(|state| {
        let controls = &state.chat_editors[KEY].transcript.workbench.actions;
        let toolbar = if submit {
            &controls.submit
        } else {
            &controls.header
        };
        let item = toolbar
            .items
            .iter()
            .find(|item| item.key == key)
            .expect("原动作项存在");
        assert!(!item.disabled, "必须先取得可用的原动作");
        let rect = toolbar.item_rect(key).expect("真实原控件命中矩形");
        assert!(rect.width > 0. && rect.height > 0.);
        let world = toolbar.transform.local_rect_to_world(rect);
        (
            crate::Point::new(world.x + world.width / 2., world.y + world.height / 2.),
            toolbar.focus_id(),
        )
    })
}
fn begin_real_press(runtime: &mut UiRuntime, submit: bool, key: &str) -> crate::Point {
    let (point, focus) = action_point(runtime, submit, key);
    assert_ne!(
        runtime.focused(),
        Some(focus),
        "初始不能借原已聚焦动作伪装Down命中"
    );
    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(outcome.application_actions.is_empty());
    assert!(
        wb(runtime).take_host_commands().is_empty(),
        "Down不能已经消费激活"
    );
    assert_eq!(
        runtime.focused(),
        Some(focus),
        "原Down必须实际聚焦本动作Toolbar"
    );
    wb(runtime).read_state(|state| {
        let actions = &state.chat_editors[KEY].transcript.workbench.actions;
        let toolbar = if submit {
            &actions.submit
        } else {
            &actions.header
        };
        assert_eq!(
            toolbar.focused_key(),
            Some(key),
            "必须按中原指定item，而不是几何外空事件"
        );
    });
    point
}
fn release_original_tail(
    runtime: &mut UiRuntime,
    point: crate::Point,
) -> Vec<EditorWorkbenchCommand> {
    let up = runtime.dispatch_event(&UiEvent::pointer_up(point));
    let click = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(up.application_actions.is_empty() && click.application_actions.is_empty());
    wb(runtime).take_host_commands()
}
fn command_observation(commands: &[EditorWorkbenchCommand]) -> Vec<serde_json::Value> {
    commands
        .iter()
        .map(|command| {
            serde_json::json!({
                "key":command.key,"payload":command.payload
            })
        })
        .collect()
}
fn other_authors(runtime: &mut UiRuntime) -> Vec<super::super::fixture::Snapshot> {
    ["ai_assistant", "chat:two"]
        .map(|key| snapshot(runtime, key))
        .into()
}

#[test]
fn ai_gesture_source_conversation_replacement_does_not_submit_new_draft() {
    let mut runtime = ready(false);
    let others = other_authors(&mut runtime);
    let old_conversation =
        wb(&mut runtime).read_state(|state| state.chat_editors[KEY].model.conversation_id.clone());
    let old_input = snapshot(&mut runtime, KEY).input;
    let point = begin_real_press(&mut runtime, true, "send");
    let mut replacement = model("different-original-conversation");
    replacement.draft = "新会话的未发送草稿🧩".into();
    assert_ne!(replacement.conversation_id, old_conversation);
    let expected_draft = replacement.draft.clone();
    // 只沿原宿主模型入口换源；不直接改Toolbar、输入、焦点或手势字段。
    wb(&mut runtime).set_chat_editor_model(KEY, replacement.clone());
    runtime.synchronize();
    render(&mut runtime);
    assert_eq!(
        snapshot(&mut runtime, KEY).input,
        old_input,
        "原Input仍由同一作者持有"
    );
    assert_eq!(
        snapshot(&mut runtime, KEY).draft,
        expected_draft,
        "正常原model发布应已装入新会话草稿"
    );
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    let before_release = snapshot(&mut runtime, KEY);
    let commands = release_original_tail(&mut runtime, point);
    let after = snapshot(&mut runtime, KEY);
    let current =
        wb(&mut runtime).read_state(|state| state.chat_editors[KEY].model.conversation_id.clone());
    eprintln!(
        "AI_GESTURE_SOURCE_BEFORE {}",
        serde_json::json!({
        "case":"conversation-change-between-down-and-tail","actual_original_down_hit":true,
        "old_conversation":old_conversation,"new_conversation":current,"expected_draft":expected_draft,
        "actual_draft_after_tail":after.draft,"commands":command_observation(&commands),
        "original_input_retained":after.input==old_input,"physical_input":false})
    );
    assert_eq!(current, replacement.conversation_id);
    assert_eq!(
        other_authors(&mut runtime),
        others,
        "另一个Chat/侧栏作者不能变化"
    );
    assert!(
        commands.is_empty(),
        "目标行为失败：旧Send按压对新会话排出了命令：{commands:?}"
    );
    assert_eq!(
        after, before_release,
        "旧按压的Up/Click不能清空或编辑新会话草稿/正文选区"
    );
}

#[test]
fn ai_gesture_source_new_to_retry_does_not_change_pressed_action_meaning() {
    let mut runtime = ready(false);
    let original = snapshot(&mut runtime, KEY);
    let others = other_authors(&mut runtime);
    let point = begin_real_press(&mut runtime, false, "new");
    let mut changed = wb(&mut runtime).read_state(|state| state.chat_editors[KEY].model.clone());
    assert!(
        changed.history_error.is_none(),
        "按下时真实动作必须是新建会话"
    );
    changed.history_error = Some("真实宿主随后发布历史读取错误".into());
    // 使用原模型更新入口，只改变真实业务语义，不构造clicked/pressed私状态。
    wb(&mut runtime).set_chat_editor_model(KEY, changed.clone());
    runtime.synchronize();
    render(&mut runtime);
    assert_eq!(snapshot(&mut runtime, KEY), original);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
    let commands = release_original_tail(&mut runtime, point);
    eprintln!(
        "AI_GESTURE_SOURCE_BEFORE {}",
        serde_json::json!({
        "case":"new-to-retry-between-down-and-tail","actual_original_down_hit":true,
        "conversation":changed.conversation_id,"history_error":changed.history_error,
        "commands":command_observation(&commands),"same_original_draft":snapshot(&mut runtime,KEY).draft==original.draft,
        "physical_input":false})
    );
    assert_eq!(
        other_authors(&mut runtime),
        others,
        "错误状态发布不能串到其它作者"
    );
    assert!(
        commands.is_empty(),
        "目标行为失败：旧New按压换义后排出了命令：{commands:?}"
    );
    assert_eq!(
        snapshot(&mut runtime, KEY),
        original,
        "旧手势不改变原Input/正文选区或草稿"
    );
}

mod recovery;
mod relocation;
