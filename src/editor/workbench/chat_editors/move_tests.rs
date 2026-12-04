//! Chat 菜单保持发起原视图，移动只更改原 Dock 归属，不重建作者或选区。
use super::*;
use crate::editor::workbench::workspace::view_regions::ViewRegion;
#[path = "move_tests/fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn each_central_chat_moves_to_real_sidebars_without_moving_default_assistant() {
    for source in ["chat:one", "chat:two"] {
        let mut runtime = fixture();
        let original = snapshots(&mut runtime);
        let side_group = group(&mut runtime, "ai_assistant");
        let other = if source == "chat:one" {
            "chat:two"
        } else {
            "chat:one"
        };
        let other_group = group(&mut runtime, other);
        let left_group = group(&mut runtime, "explorer");
        wb(&mut runtime)
            .dock_layout
            .set_panel_visible(&left_group, false);
        let left = open_move(&mut runtime, source, "move_left");
        click(&mut runtime, left);
        render(&mut runtime);
        assert_eq!(group(&mut runtime, source), group(&mut runtime, "explorer"));
        assert_eq!(
            wb(&mut runtime).view_region(source),
            ViewRegion::PrimarySidebar
        );
        assert!(
            wb(&mut runtime)
                .sidebar_tabs_keys
                .iter()
                .any(|key| key == source)
        );
        assert_eq!(group(&mut runtime, "ai_assistant"), side_group);
        assert_eq!(group(&mut runtime, other), other_group);
        assert_eq!(snapshots(&mut runtime), original);
        assert!(
            wb(&mut runtime)
                .visible_tab_keys()
                .iter()
                .any(|key| key == source)
        );
        wb(&mut runtime)
            .dock_layout
            .set_panel_visible(&side_group, false);
        let right = open_move(&mut runtime, source, "move_right");
        click(&mut runtime, right);
        render(&mut runtime);
        assert_eq!(group(&mut runtime, source), side_group);
        assert_eq!(group(&mut runtime, "ai_assistant"), side_group);
        assert_eq!(
            wb(&mut runtime).view_region(source),
            ViewRegion::SecondarySidebar
        );
        assert_eq!(group(&mut runtime, other), other_group);
        assert_eq!(snapshots(&mut runtime), original);
        assert!(
            wb(&mut runtime)
                .visible_tab_keys()
                .iter()
                .any(|key| key == source)
        );
        assert_eq!(
            wb(&mut runtime)
                .all_panels()
                .iter()
                .filter(|tab| tab.key == source)
                .count(),
            1
        );
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}
#[test]
fn switching_active_chat_while_menu_is_open_does_not_change_its_original_panel_target() {
    let mut runtime = fixture();
    let original = snapshots(&mut runtime);
    let side = group(&mut runtime, "ai_assistant");
    let two = group(&mut runtime, "chat:two");
    let left = open_move(&mut runtime, "chat:one", "move_left");
    assert!(wb(&mut runtime).show_panel_raw("chat:two"));
    render(&mut runtime);
    click(&mut runtime, left);
    render(&mut runtime);
    assert_eq!(
        group(&mut runtime, "chat:one"),
        group(&mut runtime, "explorer")
    );
    assert_eq!(group(&mut runtime, "chat:two"), two);
    assert_eq!(group(&mut runtime, "ai_assistant"), side);
    assert_eq!(snapshots(&mut runtime), original);
}
#[test]
fn closed_or_external_original_chat_cannot_recreate_a_tab_or_move_another_chat() {
    for external in [false, true] {
        let mut runtime = fixture();
        let side = group(&mut runtime, "ai_assistant");
        let two = snapshot(&mut runtime, "chat:two");
        let left = open_move(&mut runtime, "chat:one", "move_left");
        if external {
            assert!(wb(&mut runtime).take_panel("chat:one").is_some());
        } else {
            assert!(
                wb(&mut runtime)
                    .dock_layout
                    .take_tab_by_key("chat:one")
                    .is_some()
            );
        }
        click(&mut runtime, left);
        render(&mut runtime);
        assert!(!wb(&mut runtime).dock_layout.contains_tab_key("chat:one"));
        assert_eq!(group(&mut runtime, "ai_assistant"), side);
        assert_eq!(snapshot(&mut runtime, "chat:two"), two);
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}
#[test]
fn close_and_reopen_same_key_cancels_old_menu_for_reused_or_rebuilt_original_view() {
    for forget in [false, true] {
        let mut runtime = fixture();
        let side = group(&mut runtime, "ai_assistant");
        let left = open_move(&mut runtime, "chat:one", "move_left");
        let before = snapshot(&mut runtime, "chat:one");
        wb(&mut runtime)
            .dock_layout
            .take_tab_by_key("chat:one")
            .unwrap();
        if forget {
            wb(&mut runtime).forget_closed_chat_editor("chat:one");
        }
        wb(&mut runtime).open_chat_editor("chat:one", model("reopened"));
        render(&mut runtime);
        assert!(!wb(&mut runtime).context_menu.is_open());
        let reopened = snapshot(&mut runtime, "chat:one");
        if forget {
            assert_ne!(reopened.input, before.input);
        } else {
            assert_eq!(reopened, before);
        }
        let center = group(&mut runtime, "chat:one");
        click(&mut runtime, left);
        render(&mut runtime);
        assert_eq!(group(&mut runtime, "chat:one"), center);
        assert_eq!(group(&mut runtime, "ai_assistant"), side);
        let before_fresh = snapshot(&mut runtime, "chat:one");
        assert_eq!(before_fresh.input, reopened.input);
        assert_eq!(before_fresh.draft, reopened.draft);
        let fresh = open_move(&mut runtime, "chat:one", "move_left");
        click(&mut runtime, fresh);
        render(&mut runtime);
        assert_eq!(
            group(&mut runtime, "chat:one"),
            group(&mut runtime, "explorer")
        );
        assert_eq!(snapshot(&mut runtime, "chat:one"), before_fresh);
    }
}
#[test]
fn global_top_chat_position_commands_keep_their_default_assistant_target() {
    let mut runtime = fixture();
    let original = snapshots(&mut runtime);
    let one = group(&mut runtime, "chat:one");
    let two = group(&mut runtime, "chat:two");
    menu(&mut runtime, "ai");
    menu(&mut runtime, "ai/move_left");
    render(&mut runtime);
    assert_eq!(
        group(&mut runtime, "ai_assistant"),
        group(&mut runtime, "explorer")
    );
    assert_eq!(group(&mut runtime, "chat:one"), one);
    assert_eq!(group(&mut runtime, "chat:two"), two);
    assert_eq!(snapshots(&mut runtime), original);
}
