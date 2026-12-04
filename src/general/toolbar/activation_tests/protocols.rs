//! 清洁Click、原生DownClick与完整DownUpClick均恰好执行一次。
use super::*;

#[test]
fn toolbar_activation_three_original_protocols_keep_single_toggle_and_fresh_down() {
    for protocol in 0..3 {
        let mut runtime = fixture();
        let point = point(&mut runtime, "old");
        let mut events = Vec::new();
        if protocol != 0 {
            events.push(UiEvent::pointer_down(point));
        }
        if protocol == 2 {
            events.push(UiEvent::pointer_up(point));
        }
        events.push(UiEvent::pointer_click(point));
        let commands: Vec<_> = events
            .into_iter()
            .filter_map(|event| dispatch(&mut runtime, event))
            .collect();
        assert_eq!(commands, ["old"], "原协议{protocol}必须恰好一次");
        assert!(toolbar(&mut runtime).items[0].active);
        assert_eq!(full(&mut runtime, point), ["old"]);
        assert!(
            !toolbar(&mut runtime).items[0].active,
            "下一freshDown只切换一次"
        );
    }
}

#[test]
fn toolbar_activation_clean_cancel_preserves_click_only_and_disabled_eligibility() {
    let mut runtime = fixture();
    let point = point(&mut runtime, "old");
    assert!(!toolbar(&mut runtime).cancel_pending_activation());
    assert_eq!(
        dispatch(&mut runtime, UiEvent::pointer_click(point)).as_deref(),
        Some("old")
    );
    toolbar(&mut runtime).set_items(vec![
        ToolbarItem::button("locked", "禁用动作", 72.).disabled(true),
    ]);
    assert!(full(&mut runtime, point).is_empty());
    assert!(dispatch(&mut runtime, UiEvent::pointer_click(point)).is_none());
}
