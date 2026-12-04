//! 原API Before和After共用同一行为断言，实际执行由根串行调度。
use super::*;
use crate::UiEvent;
use fixture::*;

#[test]
fn ai_controls_v2_runtime_narrow_send_is_not_intercepted_by_agent_select() {
    let (mut runtime, _ctx) = fixture(140., 600.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    assert!(!geometry::compact(panel));
    let identity = root(&mut runtime).read_state(|state| state.ai_input.id());
    click(&mut runtime, geometry::send_rect(panel));
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(
        commands
            .iter()
            .filter(|command| command.key == "ai/submit")
            .count(),
        1,
        "真实Send中心不能被重叠的Agent Select提前消费"
    );
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.id()),
        identity
    );
    assert_eq!(root(&mut runtime).ai_input_draft(), "");
}

#[test]
fn ai_controls_v2_runtime_compact_narrow_input_uses_real_composer_width() {
    let (mut runtime, _ctx) = fixture(140., 250.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    assert!(geometry::compact(panel));
    let (identity, size) =
        root(&mut runtime).read_state(|state| (state.ai_input.id(), state.ai_input.size));
    assert!(size.0 >= 100., "真实输入框不能挤成1px：{size:?}");
    click(&mut runtime, geometry::input_rect(panel));
    assert_eq!(runtime.focused(), Some(identity));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("继续")));
    assert!(root(&mut runtime).ai_input_draft().contains("继续"));
}

#[test]
fn ai_controls_v2_runtime_hidden_compact_model_cannot_open_settings() {
    let (mut runtime, _ctx) = fixture(280., 250.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    assert!(geometry::compact(panel));
    let send = geometry::send_rect(panel);
    // 原隐藏model的零宽度落在Send左侧2px；真实Rect::contains包含边界。
    let actions = click(
        &mut runtime,
        Rect::new(send.x - 2., send.y, 0., send.height),
    );
    assert!(
        !actions
            .iter()
            .any(|name| name == crate::EDITOR_SETTINGS_OPEN_ACTION),
        "未绘制的model不能保留幽灵设置命中线：{actions:?}"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_controls_v2_runtime_hover_moves_between_two_original_chat_pages_and_sidebar() {
    let (mut runtime, _ctx) = multiple();
    hover(&mut runtime, "ai_assistant");
    assert_eq!(hovered(&mut runtime, "ai_assistant"), Some("send"));
    hover(&mut runtime, "chat:one");
    assert_eq!(hovered(&mut runtime, "chat:one"), Some("send"));
    assert_eq!(
        hovered(&mut runtime, "ai_assistant"),
        None,
        "移入另一Chat必须撤销原侧栏高亮"
    );
    hover(&mut runtime, "chat:two");
    assert_eq!(hovered(&mut runtime, "chat:one"), None);
    assert_eq!(hovered(&mut runtime, "chat:two"), Some("send"));
}

#[test]
fn ai_controls_v2_runtime_pointer_leave_clears_original_chat_action_hover() {
    let (mut runtime, _ctx) = multiple();
    hover(&mut runtime, "chat:one");
    assert_eq!(hovered(&mut runtime, "chat:one"), Some("send"));
    runtime.dispatch_event(&UiEvent::pointer_leave());
    for key in ["ai_assistant", "chat:one", "chat:two"] {
        assert_eq!(
            hovered(&mut runtime, key),
            None,
            "Leave后原{key}高亮必须撤销"
        );
    }
}
