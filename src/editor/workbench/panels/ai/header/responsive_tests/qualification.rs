use super::*;
use crate::{ImeEvent, UiEvent};
use fixture::*;
fn enabled(runtime: &mut crate::UiRuntime) -> bool {
    root(runtime).read_state(crate::editor::workbench::panels::ai::can_submit)
}
#[test]
fn ai_controls_v2_history_disabled_send_and_busy_stop_keep_the_original_draft() {
    let (mut runtime, mut ctx) = fixture(180., 600.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    let send = super::super::super::geometry::send_rect(panel);
    assert!(enabled(&mut runtime));
    root(&mut runtime).with_state(|state| state.ai_model.history_busy = true);
    runtime.render(&mut ctx);
    assert!(!enabled(&mut runtime));
    click(&mut runtime, send);
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_eq!(root(&mut runtime).ai_input_draft(), "原草稿");
    root(&mut runtime).with_state(|state| {
        state.ai_model.history_busy = false;
        state.ai_model.busy = true;
    });
    runtime.render(&mut ctx);
    assert!(!enabled(&mut runtime));
    hover(&mut runtime, "ai_assistant");
    assert_eq!(hovered(&mut runtime, "ai_assistant"), Some("stop"));
    click(&mut runtime, send);
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "ai/cancel");
    assert_eq!(root(&mut runtime).ai_input_draft(), "原草稿");
}
#[test]
fn ai_controls_v2_ime_preedit_disables_send_until_original_input_composition_ends() {
    let (mut runtime, _ctx) = fixture(280., 600.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    click(
        &mut runtime,
        super::super::super::geometry::input_rect(panel),
    );
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Enabled));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("pin".into(), Some(3))));
    assert!(root(&mut runtime).read_state(|state| state.ai_input.has_ime_preedit()));
    assert!(
        !enabled(&mut runtime),
        "不能把尚未提交的IME预编辑显示为可发送"
    );
    assert_eq!(root(&mut runtime).ai_input_draft(), "原草稿");
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit(String::new(), None)));
    assert!(enabled(&mut runtime));
    click(
        &mut runtime,
        super::super::super::geometry::send_rect(panel),
    );
    assert_eq!(
        root(&mut runtime)
            .take_host_commands()
            .iter()
            .filter(|command| command.key == "ai/submit")
            .count(),
        1
    );
}
#[test]
fn ai_controls_v2_original_hover_clears_when_original_chat_menu_opens() {
    let (mut runtime, _ctx) = multiple();
    hover(&mut runtime, "chat:one");
    assert_eq!(hovered(&mut runtime, "chat:one"), Some("send"));
    let panel = bounds_for(&mut runtime, "chat:one");
    click(
        &mut runtime,
        super::super::super::geometry::more_rect(panel),
    );
    assert!(root(&mut runtime).context_menu.is_open());
    for key in ["ai_assistant", "chat:one", "chat:two"] {
        assert_eq!(
            hovered(&mut runtime, key),
            None,
            "原Chat菜单不得残留背景AI提示"
        );
    }
}
#[test]
fn ai_controls_v2_submit_semantic_keeps_official_compact_svg_and_stable_existing_icons() {
    assert_eq!(crate::SemanticIcon::ChatSubmit.key(), "chat-submit");
    assert_eq!(
        crate::SemanticIcon::ChatSubmit.file_name(),
        "arrow-up-compact.svg"
    );
    assert_eq!(crate::SemanticIcon::Fallback as usize, 80);
    assert_eq!(crate::SemanticIcon::More.file_name(), "ellipsis.svg");
    assert_eq!(
        crate::SemanticIcon::ChatCancel.file_name(),
        "stop-circle.svg"
    );
    for size in [12, 15, 18, 24] {
        let icon = crate::IconData::from_semantic(crate::SemanticIcon::ChatSubmit, size).unwrap();
        assert!(matches!(
            icon.icon_type,
            crate::IconType::Semantic(crate::SemanticIcon::ChatSubmit)
        ));
        assert!(
            icon.pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] > 0)
        );
    }
}
