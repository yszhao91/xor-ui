use super::*;

fn dispatch(dock: &mut DockLayout, event: &UiEvent) -> EventPropagation {
    Component::handle_event(dock, &mut crate::core::EventCtx::default(), event)
}

#[test]
fn split_handle_drag_updates_ratio() {
    let left = DockNode::new_panel("left".to_string(), PanelTab::new("left", "Left"));
    let right = DockNode::new_panel("right".to_string(), PanelTab::new("right", "Right"));
    let root = DockNode::new_split(
        "root".to_string(),
        SplitDirection::Horizontal,
        0.5,
        left,
        right,
    );
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 400.0, 240.0)).with_root(root);
    dock.layout();

    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_down(Point::new(200.0, 120.0))),
        EventPropagation::Stop
    );
    assert!(dock.is_resizing_split());
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_move(Point::new(260.0, 120.0))),
        EventPropagation::Stop
    );
    assert!(
        dock.split_ratio("root").unwrap() > 0.60,
        "split ratio should follow drag position"
    );
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_up(Point::new(260.0, 120.0))),
        EventPropagation::Stop
    );
    assert!(!dock.is_resizing_split());
}

#[test]
fn close_button_removes_secondary_tab() {
    let panel = DockNode::Panel {
        id: "panel".to_string(),
        container: DockContainerMetadata::default(),
        tabs: vec![
            PanelTab::new("alpha", "Alpha"),
            PanelTab::new("beta", "Beta"),
        ],
        active_tab: 1,
    };
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 320.0, 200.0)).with_root(panel);
    dock.layout();

    let close_rect = dock
        .panel_tab_close_rect("panel", 1)
        .expect("secondary tab should be closable");
    assert_eq!(
        dispatch(
            &mut dock,
            &UiEvent::pointer_down(Point::new(
                close_rect.x + close_rect.width / 2.0,
                close_rect.y + close_rect.height / 2.0,
            ))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        dock.panel_tab_keys("panel").unwrap(),
        vec!["alpha".to_string()]
    );
    assert!(dock.panel_tab_close_rect("panel", 0).is_none());
}

#[test]
fn tab_click_does_not_start_drag_until_pointer_moves_past_threshold() {
    let panel = DockNode::new_panel("panel".to_string(), PanelTab::new("panel", "Panel"));
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 320.0, 200.0)).with_root(panel);
    dock.layout();

    let down = Point::new(12.0, 16.0);
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_down(down)),
        EventPropagation::Stop
    );
    assert!(!dock.is_dragging_panel());
    assert_eq!(dock.drop_zone_count(), 0);

    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_move(Point::new(15.0, 18.0))),
        EventPropagation::Stop
    );
    assert!(!dock.is_dragging_panel());
    assert_eq!(dock.drop_zone_count(), 0);

    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_move(Point::new(80.0, 80.0))),
        EventPropagation::Stop
    );
    assert!(dock.is_dragging_panel());
    assert_eq!(dock.dragging_panel_source_id(), Some("panel"));
}

#[test]
fn external_drag_center_preview_merges_tab_and_reports_visual_target() {
    let panel = DockNode::new_panel("scene".to_string(), PanelTab::new("scene", "场景"));
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 400.0, 240.0)).with_root(panel);
    dock.layout();

    let point = Point::new(200.0, 120.0);
    assert!(dock.preview_external_drag(PanelTab::new("inspector", "检查器"), point));
    assert_eq!(dock.drop_zone_count(), 5);
    assert_eq!(dock.highlighted_drop_zone_count(), 1);
    assert!(dock.dock_external_tab(PanelTab::new("inspector", "检查器"), point));
    assert_eq!(
        dock.panel_tab_keys("scene").unwrap(),
        vec!["scene".to_string(), "inspector".to_string()]
    );
}

#[test]
fn starting_tab_drag_emits_native_host_lifecycle_event() {
    let panel = DockNode::new_panel("scene".to_string(), PanelTab::new("scene", "场景"));
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 320.0, 200.0)).with_root(panel);
    dock.layout();
    dock.start_drag("scene".to_string(), 0, Point::new(30.0, 12.0));

    let events = dock.take_drag_events();
    assert!(matches!(
        events.as_slice(),
        [DockDragEvent::Started { tab, .. }] if tab.key == "scene"
    ));
}

#[test]
fn dragging_requests_frames_so_dock_preview_is_visible_before_release() {
    let panel = DockNode::new_panel("scene".to_string(), PanelTab::new("scene", "场景"));
    let dock = DockLayout::new(Rect::new(0.0, 0.0, 400.0, 240.0)).with_root(panel);
    let mut runtime = crate::core::UiRuntime::new(dock);
    runtime.root_mut().layout();

    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(24.0, 12.0)));
    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(180.0, 100.0)));
    assert!(outcome.redraw_requested);
    let dock = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<DockLayout>()
        .unwrap();
    assert!(dock.is_dragging_panel());
    assert_eq!(dock.drop_zone_count(), 5);
}

#[test]
fn edge_drop_zone_wraps_root_and_can_move_back_to_opposite_edge() {
    let left = DockNode::new_panel("left".to_string(), PanelTab::new("left", "Left"));
    let right = DockNode::new_panel("right".to_string(), PanelTab::new("right", "Right"));
    let root = DockNode::new_split(
        "root".to_string(),
        SplitDirection::Horizontal,
        0.5,
        left,
        right,
    );
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 400.0, 240.0)).with_root(root);
    dock.layout();

    let right_rect = dock.panel_rect("right").expect("right panel exists");
    assert_eq!(
        dispatch(
            &mut dock,
            &UiEvent::pointer_down(Point::new(right_rect.x + 12.0, right_rect.y + 16.0,))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_move(Point::new(-8.0, 120.0))),
        EventPropagation::Stop
    );
    assert_eq!(dock.drop_zone_count(), 1);
    assert_eq!(dock.highlighted_drop_zone_count(), 1);
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_up(Point::new(-8.0, 120.0))),
        EventPropagation::Stop
    );

    let right_after_left_drop = dock
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "right")
        .map(|(_, rect)| rect)
        .expect("right tab should be active in a left edge panel");
    assert!(
        right_after_left_drop.x <= 1.0,
        "right panel should be docked to the left edge: {right_after_left_drop:?}"
    );

    let right_panel_rect = dock.panel_rect("right").expect("right edge panel has id");
    assert_eq!(
        dispatch(
            &mut dock,
            &UiEvent::pointer_down(Point::new(
                right_panel_rect.x + 12.0,
                right_panel_rect.y + 16.0,
            ))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_move(Point::new(408.0, 120.0))),
        EventPropagation::Stop
    );
    assert_eq!(
        dispatch(&mut dock, &UiEvent::pointer_up(Point::new(408.0, 120.0))),
        EventPropagation::Stop
    );

    let right_after_right_drop = dock
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "right")
        .map(|(_, rect)| rect)
        .expect("right tab should be active in a right edge panel");
    assert!(
        right_after_right_drop.right() >= 399.0,
        "right panel should be docked back to the right edge: {right_after_right_drop:?}"
    );
}
