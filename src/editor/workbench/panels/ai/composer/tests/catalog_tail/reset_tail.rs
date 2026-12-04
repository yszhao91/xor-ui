//! 真键盘接受/提交后再输入新词段；旧指针尾不得借Default重置复活。
use super::*;

fn requery(held: bool, submitted: bool) -> (UiRuntime, UIRenderContext, Point, crate::ComponentId) {
    let (mut runtime, mut render, _, focused) = ready();
    let popup = root(&mut runtime).read_state(|state| state.ai_composer.popup);
    let caret = root(&mut runtime).read_state(|state| state.ai_input.get_cursor_rect(&render));
    assert!(
        popup.bottom() <= caret.y,
        "原4行必须真实向上：popup={popup:?} caret={caret:?}"
    );
    // 原4行和新3行须都自然向上；末行保持旧world点，不写popup或caret。
    let point = Point::new(
        popup.x + popup.width / 2.0,
        popup.y + geometry::HEADER + 3.0 * geometry::ROW + geometry::ROW / 2.0,
    );
    assert!(popup.contains(point));
    root(&mut runtime).read_state(|state| {
        assert_eq!(state.ai_composer.candidates[3].id, "diagnostics");
        assert_eq!(state.ai_composer.selected, 0);
        if let Some(metrics) = geometry::scrollbar(&state.ai_composer) {
            assert!(!metrics.track.contains(point));
        }
    });
    if held {
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        assert_eq!(runtime.focused(), Some(focused));
        assert_eq!(root(&mut runtime).ai_input_draft(), "/agent ");
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
    key(&mut runtime, KeyCode::Enter, false, submitted);
    assert_eq!(runtime.focused(), Some(focused));
    let commands = root(&mut runtime).take_host_commands();
    if submitted {
        assert_eq!(root(&mut runtime).ai_input_draft(), "");
        assert_eq!(commands.len(), 1, "必须到达原AI提交命令链");
        assert_eq!(commands[0].key, "ai/submit");
    } else {
        assert_eq!(root(&mut runtime).ai_input_draft(), "/agent general ");
        assert!(commands.is_empty(), "补全接受不是发送");
    }
    runtime.dispatch_event(&UiEvent::Edit(crate::core::EditCommand::SelectAll));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("/agent s")));
    render.clear();
    runtime.render(&mut render);
    root(&mut runtime).read_state(|state| {
        assert_eq!(state.ai_input.id(), focused);
        assert!(!state.ai_input.has_ime_preedit());
        assert_eq!(state.ai_input.value(), "/agent s");
        assert_eq!(
            state
                .ai_composer
                .candidates
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["assets", "scene", "diagnostics"],
            "新query必须经过原注册目录真实匹配三项"
        );
        let popup = state.ai_composer.popup;
        let caret = state.ai_input.get_cursor_rect(&render);
        assert!(
            popup.bottom() <= caret.y,
            "新3行必须真实向上：popup={popup:?} caret={caret:?}"
        );
        let row = crate::Rect::new(
            popup.x,
            popup.y + geometry::HEADER + 2.0 * geometry::ROW,
            popup.width,
            geometry::ROW,
        );
        assert!(
            popup.width > 0.0 && row.contains(point),
            "旧world点必须真实命中新候选行：point={point:?} popup={popup:?}"
        );
    });
    assert_eq!(runtime.focused(), Some(focused));
    assert!(root(&mut runtime).take_host_commands().is_empty());
    eprintln!(
        "AI_COMPLETION_RESET_PRECONDITION held={held} submitted={submitted} focused=true new_candidate=diagnostics new_count=3 old_world_hit=true"
    );
    (runtime, render, point, focused)
}

fn reject_old_tail(submitted: bool) {
    let (mut runtime, _, point, focused) = requery(true, submitted);
    let generation = root(&mut runtime).read_state(|state| state.ai_input.content_generation());
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let actual = root(&mut runtime).ai_input_draft();
    eprintln!("AI_COMPLETION_RESET_TAIL submitted={submitted} actual={actual:?}");
    assert_eq!(
        actual, "/agent s",
        "成功重置Composer不能把旧尾升级为新Click-only"
    );
    assert_eq!(runtime.focused(), Some(focused));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.content_generation()),
        generation
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    gesture(&mut runtime, point);
    assert_eq!(root(&mut runtime).ai_input_draft(), "/agent diagnostics ");
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_completion_keyboard_accept_reset_cannot_revive_old_pointer_tail() {
    reject_old_tail(false);
}

#[test]
fn ai_completion_submit_reset_cannot_revive_old_pointer_tail() {
    reject_old_tail(true);
}

#[test]
fn ai_completion_reset_without_old_pointer_keeps_new_click_only() {
    for submitted in [false, true] {
        let (mut runtime, _, point, focused) = requery(false, submitted);
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        assert_eq!(root(&mut runtime).ai_input_draft(), "/agent diagnostics ");
        assert_eq!(runtime.focused(), Some(focused));
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
}
