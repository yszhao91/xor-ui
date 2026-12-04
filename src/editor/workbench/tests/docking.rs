//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};

#[test]
fn editor_workbench_translates_world_events_into_local_dock_drag() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.transform_mut().set_position(120.0, 200.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let scene = workbench
        .dock_layout
        .panel_rect("scene")
        .expect("scene panel rect should exist after layout");

    let down_world = Point::new(scene.x + 12.0 + 120.0, scene.y + 16.0 + 200.0);
    let move_world = Point::new(
        scene.x + scene.width / 2.0 + 120.0,
        scene.y + scene.height / 2.0 + 200.0,
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(down_world)),
        EventPropagation::Stop
    );
    assert!(
        !workbench.dock_layout.is_dragging_panel(),
        "clicking a tab should not show drag affordances before the pointer moves"
    );
    assert_eq!(workbench.dock_layout.drop_zone_count(), 0);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(move_world)),
        EventPropagation::Stop
    );
    assert!(workbench.dock_layout.is_dragging_panel());
    assert_eq!(
        workbench.dock_layout.dragging_panel_source_id(),
        Some("scene")
    );
    assert_eq!(workbench.dock_layout.drop_zone_count(), 5);
    assert_eq!(workbench.dock_layout.highlighted_drop_zone_count(), 1);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_up(move_world)),
        EventPropagation::Stop
    );
    assert!(!workbench.dock_layout.is_dragging_panel());
    assert_eq!(workbench.dock_layout.drop_zone_count(), 0);
}

#[test]
fn editor_workbench_drops_panel_center_as_target_tab() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let scene = workbench
        .dock_layout
        .panel_rect("scene")
        .expect("scene panel rect should exist before drag");
    let inspector = workbench
        .dock_layout
        .panel_rect("inspector")
        .expect("inspector panel rect should exist before drag");
    let source = workbench.dock_layout.panel("scene").unwrap();
    let source_container = source.container.clone();
    let source_instance = source.tabs[0].instance_id();
    let target_container = workbench
        .dock_layout
        .panel("inspector")
        .unwrap()
        .container
        .clone();
    let center_ratio = workbench.dock_layout.split_ratio("center");
    let root_ratio = workbench.dock_layout.split_ratio("root");

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(Point::new(
            scene.x + 12.0,
            scene.y + 16.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(Point::new(
            inspector.x + inspector.width / 2.0,
            inspector.y + inspector.height / 2.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(workbench.dock_layout.highlighted_drop_zone_count(), 1);
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_up(Point::new(
            inspector.x + inspector.width / 2.0,
            inspector.y + inspector.height / 2.0,
        ))),
        EventPropagation::Stop
    );

    let inspector_tabs = workbench
        .dock_layout
        .panel_tab_keys("inspector")
        .expect("inspector should remain as a tab host");
    assert_eq!(
        inspector_tabs,
        vec!["inspector".to_string(), "scene".to_string()]
    );
    // 最后一个Tab转移不撤销Editor容器资格；空编辑区仍是同一真实Drop表面。
    let empty = workbench.dock_layout.panel("scene").unwrap();
    assert!(empty.tabs.is_empty());
    assert_eq!(empty.container, &source_container);
    assert_eq!(empty.container.empty, crate::DockEmptyBehavior::KeepVisible);
    assert!(empty.has_geometry());
    assert_eq!(workbench.dock_layout.panel_rect("scene"), Some(scene));
    assert_eq!(
        workbench.dock_layout.panel_rect("inspector"),
        Some(inspector)
    );
    assert_eq!(workbench.dock_layout.split_ratio("center"), center_ratio);
    assert_eq!(workbench.dock_layout.split_ratio("root"), root_ratio);
    let target = workbench.dock_layout.panel("inspector").unwrap();
    assert_eq!(target.container, &target_container);
    assert_eq!(target.tabs[1].instance_id(), source_instance);
    assert_eq!(
        workbench
            .all_panels()
            .iter()
            .filter(|tab| tab.key == "scene")
            .count(),
        1
    );

    let inspector_after = workbench
        .dock_layout
        .panel_rect("inspector")
        .expect("inspector panel should still exist after merge");
    assert!(
        workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, rect)| key == "scene" && (rect.x - inspector_after.x).abs() <= 0.01),
        "dropped scene tab should become active in inspector tab host"
    );

    assert_eq!(
        workspace::view_regions::presentation_for_profile(
            &workbench.profile,
            workbench.dock_layout.panel("inspector").unwrap()
        ),
        crate::core::DockTabPresentation::Document,
        "多Tab侧栏不能退化为只命中活动Scene的TitleOnly标题"
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(Point::new(
            inspector_after.x + 12.0,
            inspector_after.y + 16.0,
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_up(Point::new(
            inspector_after.x + 12.0,
            inspector_after.y + 16.0,
        ))),
        EventPropagation::Stop
    );
    assert!(
        workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, rect)| {
                key == "inspector" && (rect.x - inspector_after.x).abs() <= 0.01
            }),
        "clicking the existing inspector tab should activate it"
    );

    assert!(
        workbench
            .dock_layout
            .panel_tab_close_rect("inspector", 1)
            .is_none(),
        "常驻场景关闭收敛到原右键菜单，标签不重复显示X"
    );
    assert!(workbench.activate_panel_tab("scene"));
    let header = Point::new(inspector_after.x + 12.0, inspector_after.y + 16.0);
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer(
            header,
            xor_ui::PointerButton::Right,
            xor_ui::PointerPhase::Click
        )),
        EventPropagation::Stop
    );
    for key in [KeyCode::Home, KeyCode::Down, KeyCode::Enter] {
        assert_eq!(
            workbench.handle_event(&UiEvent::Keyboard(KeyboardEvent {
                key,
                event_type: KeyboardEventType::Down,
                ctrl: false,
                shift: false,
                alt: false,
                meta: false,
                repeat: false,
            })),
            EventPropagation::Stop
        );
    }
    assert_eq!(
        workbench
            .dock_layout
            .panel_tab_keys("inspector")
            .expect("inspector tab host should remain after closing merged tab"),
        vec!["inspector".to_string()]
    );
}

#[test]
fn editor_workbench_resizes_dock_split_with_drag_handle() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let dock_bounds = workbench.dock_layout.bounds;
    let before_ratio = workbench
        .dock_layout
        .split_ratio("root")
        .expect("root split ratio should exist");
    let down = Point::new(
        dock_bounds.x + dock_bounds.width * before_ratio,
        dock_bounds.y + dock_bounds.height / 2.0,
    );
    let move_left = Point::new(down.x - 120.0, down.y);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(down)),
        EventPropagation::Stop
    );
    assert!(workbench.dock_layout.is_resizing_split());
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_move(move_left)),
        EventPropagation::Stop
    );

    let after_ratio = workbench
        .dock_layout
        .split_ratio("root")
        .expect("root split ratio should still exist");
    assert!(
        after_ratio < before_ratio - 0.05,
        "dragging root split left should reduce ratio, before={before_ratio}, after={after_ratio}"
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_up(move_left)),
        EventPropagation::Stop
    );
    assert!(!workbench.dock_layout.is_resizing_split());
}
