use super::*;
use crate::general::ToolbarItemKind;

fn mode_keys(items: &[ToolbarItem]) -> Vec<&str> {
    items
        .iter()
        .filter_map(|item| {
            item.key
                .strip_prefix("edit_mode/")
                .filter(|mode| *mode != "pop")
                .map(|_| item.key.as_str())
        })
        .collect()
}

#[test]
fn context_exit_uses_back_semantics_in_both_original_ribbon_projections() {
    let profile = EditorWorkbenchProfile {
        grouped_toolbar: true,
        show_edit_mode_stack: true,
        ..Default::default()
    };
    let mut state = EditorWorkbenchState::new_for_profile(profile);
    assert!(state.set_scene_edit_mode(SceneEditModeId::SKETCH));
    let rect = Rect::new(0.0, 0.0, 4096.0, 96.0);
    for items in [
        EditorWorkbench::grouped_toolbar_items(rect, &state, &profile),
        EditorWorkbench::task_ribbon_items(rect, &state, &profile),
    ] {
        let item = items
            .iter()
            .find(|item| item.key == "edit_mode/pop")
            .unwrap();
        assert_eq!(item.icon, Some(crate::SemanticIcon::Back));
        assert!(!item.label.is_empty());
    }
}

#[test]
fn context_ribbon_and_dock_use_the_same_product_bounds() {
    let profile = EditorWorkbenchProfile {
        grouped_toolbar: true,
        show_edit_mode_stack: true,
        ..EditorWorkbenchProfile::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1024.0, 768.0, profile);
    workbench.layout();
    let toolbar = workbench.toolbar_rect();
    assert_eq!(toolbar.height, 96.0);
    assert_eq!(toolbar.bottom(), workbench.dock_bounds().y);
    let context = workbench.toolbar_item_rect("edit_mode/object").unwrap();
    let select = workbench.toolbar_item_rect("select").unwrap();
    assert!(context.bottom() < select.y);
    workbench.set_size(320.0, 600.0);
    workbench.layout();
    for item in &workbench.toolbar.items {
        if item.key.is_empty() {
            continue;
        }
        let rect = workbench.toolbar_item_rect(&item.key).unwrap();
        assert!(
            rect.x >= 0.0 && rect.right() <= 320.0,
            "{}超出窄工具带",
            item.key
        );
    }
}

#[test]
fn edit_mode_toolbar_projects_stack_not_entire_registry() {
    let profile = EditorWorkbenchProfile {
        grouped_toolbar: true,
        show_edit_mode_stack: true,
        ..EditorWorkbenchProfile::default()
    };
    let mut state = EditorWorkbenchState::new_for_profile(profile);
    let rect = Rect::new(0.0, 0.0, 4096.0, 34.0);
    let root_items = EditorWorkbench::toolbar_items(rect, &state, &profile);
    assert_eq!(mode_keys(&root_items), vec!["edit_mode/object"]);
    assert!(state.set_scene_edit_mode(SceneEditModeId::SKETCH));
    let nested_items = EditorWorkbench::toolbar_items(rect, &state, &profile);
    assert_eq!(
        mode_keys(&nested_items),
        vec!["edit_mode/object", "edit_mode/sketch"]
    );
}

#[test]
fn overflow_control_stays_visible_at_trailing_edge() {
    let profile = EditorWorkbenchProfile {
        toolbar_overflow_label: "更多",
        toolbar_overflow_tooltip: "显示更多命令",
        ..EditorWorkbenchProfile::default()
    };
    let items = model::fit(
        vec![
            ToolbarItem::button("first", "First", 120.0),
            ToolbarItem::separator(),
            ToolbarItem::button("second", "Second", 120.0),
            ToolbarItem::button("third", "Third", 120.0),
        ],
        120.0,
        &profile,
    );
    let overflow = items
        .iter()
        .find(|item| item.key == "toolbar/overflow")
        .expect("窄工具带必须提供可发现的溢出入口");
    assert_eq!(overflow.label, "更多");
    assert_eq!(overflow.icon, Some(crate::core::SemanticIcon::ChevronDown));
    assert_eq!(overflow.placement, ToolbarItemPlacement::End);
    assert!(
        items
            .iter()
            .any(|item| item.kind == ToolbarItemKind::Separator)
    );
}

#[test]
fn profile_can_keep_command_picker_visible_on_wide_toolbar() {
    let profile = EditorWorkbenchProfile {
        grouped_toolbar: true,
        toolbar_overflow_always_visible: true,
        ..EditorWorkbenchProfile::default()
    };
    let state = EditorWorkbenchState::new_for_profile(profile);
    let items = EditorWorkbench::toolbar_items(Rect::new(0.0, 0.0, 4096.0, 34.0), &state, &profile);

    assert!(items.iter().any(|item| item.key == "toolbar/overflow"));
}

#[test]
fn stable_toolbar_sync_reuses_items_and_change_rebuilds_once() {
    let mut workbench = EditorWorkbench::new(1280.0, 800.0);
    let initial_count = workbench.toolbar_model_rebuilds;
    let initial_items = workbench.toolbar.items.as_ptr();
    workbench.synchronize_toolbar_model();
    workbench.synchronize_toolbar_model();
    assert_eq!(workbench.toolbar_model_rebuilds, initial_count);
    assert_eq!(workbench.toolbar.items.as_ptr(), initial_items);
    workbench.with_state(|state| state.set_scene_tool(SceneToolMode::Rotate));
    workbench.synchronize_toolbar_model();
    assert_eq!(workbench.toolbar_model_rebuilds, initial_count + 1);
    workbench.synchronize_toolbar_model();
    assert_eq!(workbench.toolbar_model_rebuilds, initial_count + 1);
}

#[test]
fn runtime_controls_follow_play_pause_and_step_availability() {
    let profile = crate::editor::workbench::tests::fixture::reference_runtime_profile();
    let mut state = EditorWorkbenchState::new_for_profile(profile);
    let rect = Rect::new(0.0, 0.0, 1280.0, 34.0);
    let stopped = EditorWorkbench::toolbar_items(rect, &state, &profile);
    assert_eq!(
        stopped.iter().find(|i| i.key == "play").unwrap().icon,
        Some(crate::core::SemanticIcon::Play)
    );
    assert!(stopped.iter().find(|i| i.key == "pause").unwrap().disabled);
    assert!(stopped.iter().find(|i| i.key == "step").unwrap().disabled);

    state.play_mode = true;
    let playing = EditorWorkbench::toolbar_items(rect, &state, &profile);
    for key in ["play", "pause", "step"] {
        let before = EditorWorkbench::toolbar_for_state(
            rect,
            &EditorWorkbenchState::new_for_profile(profile),
            &profile,
        )
        .item_rect(key);
        let after = EditorWorkbench::toolbar_for_state(rect, &state, &profile).item_rect(key);
        assert_eq!(before, after, "运行状态不能改变控件命中位置");
    }
    let stop = playing.iter().find(|i| i.key == "play").unwrap();
    assert_eq!(stop.icon, Some(crate::core::SemanticIcon::Stop));
    assert_eq!(
        stop.tooltip.as_deref(),
        Some(t("editor.tooltip_stop").as_str())
    );
    assert!(playing.iter().find(|i| i.key == "step").unwrap().disabled);
    assert_eq!(
        EditorWorkbench::toolbar_action_for_key(rect, "play", &profile),
        Some(EditorAction::TogglePlayMode)
    );

    state.runtime_paused = true;
    let paused = EditorWorkbench::toolbar_items(rect, &state, &profile);
    let resume = paused.iter().find(|i| i.key == "pause").unwrap();
    assert_eq!(resume.icon, Some(crate::core::SemanticIcon::Play));
    assert_eq!(
        resume.tooltip.as_deref(),
        Some(t("editor.tooltip_resume").as_str())
    );
    assert!(!paused.iter().find(|i| i.key == "step").unwrap().disabled);
}

#[test]
fn standard_wide_names_do_not_move_runtime_controls_between_states_or_expand_compact() {
    let profile = crate::editor::workbench::tests::fixture::reference_runtime_profile();
    let mut state = EditorWorkbenchState::new_for_profile(profile);
    let wide = Rect::new(0.0, 0.0, 1440.0, 34.0);
    let before = EditorWorkbench::toolbar_for_state(wide, &state, &profile);
    for key in ["move", "rotate", "scale", "play", "pause", "step"] {
        assert!(
            !before
                .items
                .iter()
                .find(|item| item.key == key)
                .unwrap()
                .label
                .is_empty()
        );
    }
    let compact =
        EditorWorkbench::toolbar_for_state(Rect::new(0.0, 0.0, 420.0, 34.0), &state, &profile);
    assert!(
        compact
            .items
            .iter()
            .filter(|item| !item.key.is_empty())
            .all(|item| item.label.is_empty())
    );
    for (playing, paused) in [(true, false), (true, true), (false, false)] {
        state.play_mode = playing;
        state.runtime_paused = paused;
        let current = EditorWorkbench::toolbar_for_state(wide, &state, &profile);
        for key in ["play", "pause", "step"] {
            assert_eq!(before.item_rect(key), current.item_rect(key));
            assert!(current.item_rect(key).unwrap().right() <= wide.width);
        }
    }
}
