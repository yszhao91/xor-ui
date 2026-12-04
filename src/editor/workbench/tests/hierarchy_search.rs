//! 搜索通过真实焦点路由工作，并保留场景选择与原展开状态。
use super::{fixture::*, *};
use xor_ui::core::UiRuntime;

#[test]
fn hierarchy_search_keeps_parent_path_and_escape_restores_tree() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let content =
        EditorWorkbench::dock_content_rect(workbench.dock_layout.panel_rect("hierarchy").unwrap());
    let expanded = workbench.read_state(|state| state.expanded_entity_ids.clone());
    let selected = workbench.selected_entity_id();
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        content.x + 40.0,
        content.y + 18.0,
    )));
    runtime.dispatch_event(&UiEvent::Text(xor_ui::TextEvent::new("terrain_chunk_00")));
    {
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert!(workbench.read_state(|state| state.hierarchy_search.focused));
        let tree =
            workbench.read_state(|state| EditorWorkbench::hierarchy_tree_for_state(content, state));
        assert!(tree.visible_row_count() < workbench.read_state(|state| state.entities.len()));
        assert!(tree.row_rect_for_key("terrain_chunk_00").is_some());
        assert_eq!(workbench.selected_entity_id(), selected);
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Delete));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F5));
    {
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert!(workbench.take_host_commands().is_empty());
        assert!(!workbench.read_state(|state| state.play_mode));
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(workbench.read_state(|state| state.hierarchy_search.value().is_empty()));
    assert_eq!(
        workbench.read_state(|state| state.expanded_entity_ids.clone()),
        expanded
    );
}

#[test]
fn search_accepts_chinese_and_does_not_rewrite_original_names() {
    let workbench = reference_workbench(980.0, 640.0);
    workbench.with_state(|state| {
        state.entities[0].label = "摄影棚 HDR 照明与反射".to_string();
        state.scene_hierarchy_revision += 1;
        state.hierarchy_search.set_value("摄影棚 hdr");
    });
    let tree = workbench.read_state(|state| {
        EditorWorkbench::hierarchy_tree_for_state(Rect::new(0.0, 0.0, 220.0, 400.0), state)
    });
    assert_eq!(tree.visible_row_count(), 1);
    assert_eq!(
        workbench.read_state(|state| state.entities[0].label.clone()),
        "摄影棚 HDR 照明与反射"
    );
}
