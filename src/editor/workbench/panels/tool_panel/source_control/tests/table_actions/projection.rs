//! 幂等投影仍服从原模型/几何/取消事务；不读stamp或计数器镜像实现。
use super::*;

fn changes(value: &mut EditorToolPanelModel) -> &mut EditorToolTable {
    value
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.items)
        .find_map(|item| match item {
            EditorToolPanelItem::Table(table) if table.id.as_str() == "changes" => Some(table),
            _ => None,
        })
        .unwrap()
}

fn layout(runtime: &mut UiRuntime) -> ToolPanelLayout {
    let root = wb(runtime);
    let rect = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, rect)| {
            (key == "scm-fixture").then(|| EditorWorkbench::dock_content_rect(rect))
        })
        .unwrap();
    root.read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        build(rect, &session.model, session.scroll_y)
    })
}

fn target(runtime: &mut UiRuntime, expected: Option<&str>) -> (String, Point) {
    let layout = layout(runtime);
    let (path, rect) = layout
        .hits
        .into_iter()
        .find_map(|(hit, rect)| {
            let visible = rect.intersection(layout.content_clip);
            match hit {
                ToolPanelHit::TableAction(table, Some(row), action)
                    if table.as_str() == "changes"
                        && action.as_str() == "stage"
                        && expected.is_none_or(|value| row.as_str() == value)
                        && visible.width > 0.
                        && visible.height > 0. =>
                {
                    Some((row.to_string(), visible))
                }
                _ => None,
            }
        })
        .unwrap();
    let (x, y) = wb(runtime)
        .transform
        .world_transform
        .transform_point(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    (path, Point::new(x, y))
}

fn gesture(runtime: &mut UiRuntime, point: Point) -> Vec<EditorToolPanelRequest> {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    wb(runtime).take_tool_panel_requests_for(&["scm-fixture"])
}

fn assert_one(requests: &[EditorToolPanelRequest], path: &str, revision: u64) {
    assert_eq!(requests.len(), 1);
    let EditorToolPanelRequest::Action(action) = &requests[0] else {
        panic!("只能沿原Action")
    };
    assert_eq!(action.action_id.as_str(), "stage");
    assert_eq!(action.revision, revision);
    assert_eq!(action.table_selections.len(), 1);
    assert_eq!(
        action.table_selections[&"changes".into()],
        vec![EditorToolRowId::from(path)]
    );
}

#[test]
fn scm_projection_same_revision_publish_invalidates_enabled_and_row_identity() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let (_, point) = target(&mut runtime, None);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    let mut next = model();
    changes(&mut next).rows[0].enabled = false;
    assert_eq!(next.revision, 7);
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(next));
    runtime.synchronize();
    frame(&mut runtime);
    let mut registered = false;
    wb(&mut runtime).with_state(|state| {
        state
            .tool_panel_sessions
            .get_mut("scm-fixture")
            .unwrap()
            .scm_actions
            .visit_controls(&mut |component| {
                let toolbar = component
                    .as_any_mut()
                    .downcast_mut::<crate::Toolbar>()
                    .unwrap();
                registered |= toolbar.items.iter().any(|item| {
                    serde_json::from_str::<(String, Option<String>, String)>(&item.key)
                        .is_ok_and(|(table, _, _)| table == "changes")
                });
            });
    });
    assert!(!registered, "同rev全部禁用后原Toolbar须退出原FM可见树");
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
    let mut next = model();
    let row = &mut changes(&mut next).rows[0];
    row.id = "same-revision/new.rs".into();
    row.cells
        .insert("path".into(), "same-revision/new.rs".into());
    let mut second = EditorToolTableRow::new("same-revision/second.rs");
    second
        .cells
        .insert("path".into(), "same-revision/second.rs".into());
    changes(&mut next).rows.push(second);
    assert_eq!(next.revision, 7);
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(next));
    runtime.synchronize();
    frame(&mut runtime);
    let (path, point) = target(&mut runtime, Some("same-revision/second.rs"));
    assert_eq!(path, "same-revision/second.rs");
    assert_one(&gesture(&mut runtime, point), &path, 7);
    assert_eq!(input_snapshot(&mut runtime), input);
}

#[test]
fn scm_projection_local_section_toggle_and_host_visibility_reconfigure_original_actions() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let header = layout(&mut runtime)
        .section_headers
        .into_iter()
        .find_map(|(id, rect)| (id.as_str() == "changes").then_some(rect))
        .unwrap();
    let (x, y) = wb(&mut runtime)
        .transform
        .world_transform
        .transform_point(header.x + 8., header.y + header.height * 0.5);
    let point = Point::new(x, y);
    assert!(gesture(&mut runtime, point).is_empty());
    runtime.synchronize();
    frame(&mut runtime);
    assert!(
        !layout(&mut runtime)
            .table_rows
            .iter()
            .any(|(id, _, _)| id.as_str() == "changes")
    );
    assert!(gesture(&mut runtime, point).is_empty());
    runtime.synchronize();
    frame(&mut runtime);
    let (path, row) = target(&mut runtime, None);
    assert_one(&gesture(&mut runtime, row), &path, 7);
    assert!(wb(&mut runtime).activate_panel_tab("hierarchy"));
    runtime.synchronize();
    frame(&mut runtime);
    assert!(wb(&mut runtime).activate_panel_tab("scm-fixture"));
    runtime.synchronize();
    frame(&mut runtime);
    let (path, row) = target(&mut runtime, None);
    assert_one(&gesture(&mut runtime, row), &path, 7);
    assert_eq!(input_snapshot(&mut runtime), input);
}

#[test]
fn scm_projection_scroll_resize_transform_and_cancel_keep_real_hit_and_input() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let mut next = model();
    next.revision = 8;
    changes(&mut next).rows = (0..80)
        .map(|index| {
            let path = format!("scroll/{index:03}.rs");
            let mut row = EditorToolTableRow::new(path.clone());
            row.cells.insert("path".into(), path);
            row
        })
        .collect();
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(next));
    runtime.synchronize();
    frame(&mut runtime);
    let (first, point) = target(&mut runtime, None);
    runtime.dispatch_event(&UiEvent::Wheel(crate::core::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.,
        delta_y: -120.,
        wheel_type: crate::core::WheelType::Pixel,
        position: point,
    }));
    runtime.synchronize();
    frame(&mut runtime);
    assert!(
        wb(&mut runtime).read_state(|state| state.tool_panel_sessions["scm-fixture"].scroll_y > 0.)
    );
    let (path, point) = target(&mut runtime, None);
    assert_ne!(path, first);
    assert_one(&gesture(&mut runtime, point), &path, 8);
    wb(&mut runtime).set_size(1100., 650.);
    wb(&mut runtime).transform.set_position(31., 23.);
    wb(&mut runtime).update_transform(&Transform2D::identity());
    runtime.synchronize();
    frame(&mut runtime);
    let (path, point) = target(&mut runtime, None);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
    assert_one(&gesture(&mut runtime, point), &path, 8);
    assert_eq!(input_snapshot(&mut runtime), input);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
