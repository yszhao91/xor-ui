//! 负向合同必须先取得真实动作焦点；Before 缺口不会被无焦点空断言掩盖。
use super::*;

#[test]
fn ai_keyboard_actions_hidden_and_same_key_reopen_invalidate_old_action_focus() {
    let mut runtime = ready(false);
    let old = focus_action(&mut runtime, Action::Settings);
    assert!(wb(&mut runtime).show_panel_raw("chat:two"));
    runtime.synchronize();
    render(&mut runtime);
    assert_ne!(runtime.focused(), Some(old));
    dispatch_key(&mut runtime, KeyCode::Enter, false, true).assert_silent();
    dispatch_key(&mut runtime, KeyCode::Space, false, true).assert_silent();
    assert!(wb(&mut runtime).show_panel_raw(KEY));
    runtime.synchronize();
    render(&mut runtime);
    let old = focus_action(&mut runtime, Action::Settings);
    let original_input = snapshot(&mut runtime, KEY).input;
    let instance = wb(&mut runtime)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == KEY)
        .unwrap()
        .instance_id();
    assert!(wb(&mut runtime).dock_layout.close_tab_by_key(KEY));
    // 两次布局变更间不额外同步，覆盖同 key、原作者保留但 Tab 实例换代。
    wb(&mut runtime).open_chat_editor(KEY, model("replacement-must-not-replace-original-author"));
    let next = wb(&mut runtime)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == KEY)
        .unwrap()
        .instance_id();
    assert_ne!(instance, next);
    runtime.synchronize();
    render(&mut runtime);
    assert_eq!(snapshot(&mut runtime, KEY).input, original_input);
    assert_ne!(
        runtime.focused(),
        Some(old),
        "重开不能延用旧 Tab 的动作焦点"
    );
    dispatch_key(&mut runtime, KeyCode::Enter, false, true).assert_silent();
    dispatch_key(&mut runtime, KeyCode::Space, false, true).assert_silent();
}

#[test]
fn ai_keyboard_actions_pending_and_moved_chat_do_not_inherit_action_focus() {
    let mut source = ready(false);
    let before_focus = snapshots(&mut source);
    let focused = focus_action(&mut source, Action::Settings);
    // 原 Tab 导航先真实点击 Input，按既有合同清本页正文选区；迁移从此处开始。
    let original = snapshots(&mut source);
    assert_eq!(original[0], before_focus[0], "默认助手的原作者与选区不变");
    assert_eq!(original[2], before_focus[2], "另一 Chat 的原作者与选区不变");
    assert_eq!(original[1].input, before_focus[1].input);
    assert_eq!(original[1].draft, before_focus[1].draft);
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    assert_eq!(
        source.focused(),
        Some(focused),
        "隐藏 Pending 不能取消源动作焦点"
    );
    dispatch_key(&mut destination, KeyCode::Enter, false, true).assert_silent();
    dispatch_key(&mut destination, KeyCode::Space, false, true).assert_silent();
    assert_one_activation(&mut source, Action::Settings, KeyCode::Enter);
    let instance = request.tab.instance_id();
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    assert_ne!(source.focused(), Some(focused));
    dispatch_key(&mut source, KeyCode::Enter, false, true).assert_silent();
    dispatch_key(&mut source, KeyCode::Space, false, true).assert_silent();
    wb(&mut destination).activate_detached_host();
    destination.synchronize();
    render(&mut destination);
    assert_eq!(wb(&mut destination).all_panels()[0].instance_id(), instance);
    assert_eq!(
        destination.focused(),
        None,
        "迁移原组件不能复制源 Runtime 焦点"
    );
    dispatch_key(&mut destination, KeyCode::Enter, false, true).assert_silent();
    dispatch_key(&mut destination, KeyCode::Space, false, true).assert_silent();
    assert_eq!(snapshots(&mut source), original);
    // 新宿主之后必须能经自己的原 Tab 导航重新取得真实动作焦点。
    focus_action(&mut destination, Action::Settings);
    assert_one_activation(&mut destination, Action::Settings, KeyCode::Space);
}
