//! 原Tab换代/发布宿主迁移保手势屏障，原作者不复制、旧焦点不转交。
use super::recovery::{fresh_pointer, inner};
use super::*;

#[test]
fn ai_gesture_source_same_key_reopen_keeps_tail_silent_and_fresh_send_works() {
    let mut runtime = ready(false);
    let others = other_authors(&mut runtime);
    let point = begin_real_press(&mut runtime, true, "send");
    let before = snapshot(&mut runtime, KEY);
    let old_focus = runtime.focused();
    let old_tab = wb(&mut runtime)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == KEY)
        .unwrap()
        .instance_id();
    assert!(wb(&mut runtime).dock_layout.close_tab_by_key(KEY));
    wb(&mut runtime).open_chat_editor(KEY, model("replacement-must-not-replace-author"));
    let new_tab = wb(&mut runtime)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == KEY)
        .unwrap()
        .instance_id();
    assert_ne!(old_tab, new_tab);
    runtime.synchronize();
    render(&mut runtime);
    assert_ne!(
        runtime.focused(),
        old_focus,
        "新Tab在注册阶段就必须退出旧动作焦点"
    );
    assert_eq!(snapshot(&mut runtime, KEY), before);
    assert!(release_original_tail(&mut runtime, point).is_empty());
    assert_eq!(snapshot(&mut runtime, KEY), before);
    let commands = fresh_pointer(&mut runtime, true, "send");
    assert_eq!(inner(&commands, "ai/submit")["prompt"], before.draft.trim());
    assert_eq!(snapshot(&mut runtime, KEY).input, before.input);
    assert_eq!(other_authors(&mut runtime), others);
}

#[test]
fn ai_gesture_source_moved_original_view_keeps_tail_silent_until_fresh_destination_down() {
    let mut source = ready(false);
    let others = other_authors(&mut source);
    begin_real_press(&mut source, true, "send");
    let before = snapshot(&mut source, KEY);
    let request = request(&mut source, KEY);
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    assert_eq!(snapshot(&mut source, KEY), before);
    wb(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    wb(&mut destination).activate_detached_host();
    destination.synchronize();
    render(&mut destination);
    assert_eq!(destination.focused(), None, "目的Runtime不能继承源动作焦点");
    assert_eq!(snapshot(&mut destination, KEY), before);
    let (point, _) = action_point(&mut destination, true, "send");
    assert!(release_original_tail(&mut destination, point).is_empty());
    assert_eq!(snapshot(&mut destination, KEY), before);
    let commands = fresh_pointer(&mut destination, true, "send");
    assert_eq!(inner(&commands, "ai/submit")["prompt"], before.draft.trim());
    assert_eq!(snapshot(&mut destination, KEY).input, before.input);
    assert_eq!(other_authors(&mut source), others);
}
