//! 原Toolbar几何与原SCM命中矩形的独立oracle。
use super::*;

#[test]
fn scm_table_actions_toolbar_geometry_matches_original_action_rects() {
    let mut runtime = ready();
    let root = wb(&mut runtime);
    let bounds = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, bounds)| {
            (key == "scm-fixture").then(|| EditorWorkbench::dock_content_rect(bounds))
        })
        .unwrap();
    let parent = root.transform.world_transform;
    let count = root.with_state(|state| {
        let session = state.tool_panel_sessions.get_mut("scm-fixture").unwrap();
        let layout = build(bounds, &session.model, session.scroll_y);
        let mut count = 0;
        session.scm_actions.visit_controls(&mut |component| {
            let toolbar = component
                .as_any_mut()
                .downcast_mut::<crate::Toolbar>()
                .unwrap();
            for item in &toolbar.items {
                let (table, row, action): (String, Option<String>, String) =
                    serde_json::from_str(&item.key).unwrap();
                let original = layout
                    .hits
                    .iter()
                    .find_map(|(hit, rect)| match hit {
                        ToolPanelHit::TableAction(id, value, operation)
                            if id.as_str() == table
                                && value.as_ref().map(|id| id.as_str()) == row.as_deref()
                                && operation.as_str() == action =>
                        {
                            Some(*rect)
                        }
                        _ => None,
                    })
                    .unwrap();
                let actual = toolbar.item_rect(&item.key).unwrap();
                for (x, y, expected_x, expected_y) in [
                    (actual.x, actual.y, original.x, original.y),
                    (
                        actual.right(),
                        actual.bottom(),
                        original.right(),
                        original.bottom(),
                    ),
                ] {
                    let actual = toolbar.transform.world_transform.transform_point(x, y);
                    let expected = parent.transform_point(expected_x, expected_y);
                    assert!((actual.0 - expected.0).abs() < 0.01);
                    assert!((actual.1 - expected.1).abs() < 0.01);
                }
                count += 1;
            }
        });
        count
    });
    assert_eq!(count, 4, "两原表的单行和整组动作均走原Toolbar实际矩形");
}

#[test]
fn scm_table_actions_runtime_geometry_sync_preserves_original_down() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let (path, _, point) = stage_target(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    for _ in 0..3 {
        runtime.synchronize();
        frame(&mut runtime);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        assert!(
            wb(&mut runtime)
                .take_tool_panel_requests_for(&["scm-fixture"])
                .is_empty()
        );
    }
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let requests = wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    assert_eq!(requests.len(), 1, "同模型几何刷新不能取消原Down或重复发布");
    let EditorToolPanelRequest::Action(action) = &requests[0] else {
        panic!("须沿原请求")
    };
    assert_eq!(action.action_id.as_str(), "stage");
    assert_eq!(action.revision, 7);
    assert_eq!(
        action.table_selections[&"changes".into()],
        vec![EditorToolRowId::from(path)]
    );
    assert_eq!(input_snapshot(&mut runtime), input);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
