//! Footer单一原Toolbar保持两动作完整手势、取消准入和实际键盘所有者。
use super::*;

#[test]
fn settings_footer_original_rects_one_toolbar_and_single_pointer_commit() {
    let mut runtime = runtime();
    let window = root(&mut runtime);
    let (cancel, save) = window.action_rects();
    for (key, expected) in [("cancel", cancel), ("save", save)] {
        let actual = window.actions.item_rect(key).unwrap();
        assert_eq!(
            window.actions.transform.local_rect_to_world(actual),
            expected
        );
    }
    assert!(!window.actions.items[0].primary);
    assert!(window.actions.items[1].primary);
    assert!(!window.actions.items.iter().any(|item| item.active));
    let toolbar = window.actions.focus_id();
    let applied = click(&mut runtime, center(save));
    assert_eq!(applied.len(), 1, "Up后Click不能重复提交");
    assert_eq!(applied[0].name, EDITOR_SETTINGS_APPLY_ACTION);
    assert_ne!(
        runtime.focused(),
        Some(toolbar),
        "原Footer pointer不抢正文焦点"
    );
    let closed = click(&mut runtime, center(cancel));
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].name, EDITOR_SETTINGS_CLOSE_ACTION);
}

#[test]
fn settings_footer_invalid_json_cancel_remains_reachable_without_validation() {
    let mut runtime = runtime();
    let input = json_input(&mut runtime);
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("{invalid-draft")));
    let cancel = center(root(&mut runtime).action_rects().0);
    let closed = click(&mut runtime, cancel);
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].name, EDITOR_SETTINGS_CLOSE_ACTION);
    assert_eq!(input_state(&mut runtime, input).0, "{invalid-draft");
    assert_eq!(runtime.focused(), Some(input));
}

#[test]
fn settings_footer_presentation_and_json_keep_the_actual_action_focus_registered() {
    let mut runtime = runtime();
    let original = root(&mut runtime).actions.focus_id();
    json_input(&mut runtime);
    let mut reached = false;
    for _ in 0..16 {
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
        if runtime.focused() == Some(original) {
            reached = true;
            break;
        }
    }
    assert!(reached, "JSON分支不能跳过原Footer children注册");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(root(&mut runtime).actions.focused_key(), Some("cancel"));
    let closed = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(closed.application_actions.len(), 1);
    assert_eq!(
        closed.application_actions[0].name,
        EDITOR_SETTINGS_CLOSE_ACTION
    );

    let mut runtime = UiRuntime::new(
        EditorSettingsWindow::new(model(), 920., 720.)
            .with_presentation("原宿主表单", "执行原命令"),
    );
    render(&mut runtime);
    assert_eq!(
        root(&mut runtime).actions.accessible_actions()[1].name,
        "执行原命令"
    );
    let save = center(root(&mut runtime).action_rects().1);
    let actions = click(&mut runtime, save);
    assert_eq!(actions.len(), 1);
    assert_eq!(
        actions[0].name, EDITOR_SETTINGS_APPLY_ACTION,
        "自定义正文仍走原类型化动作，不增执行器"
    );
}
