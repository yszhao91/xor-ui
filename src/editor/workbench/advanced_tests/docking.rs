//! 按职责搬迁的既有工作台合同。
use super::*;

#[test]
fn dock_detach_creates_single_panel_workbench_and_can_reattach() {
    let mut main = EditorWorkbench::new(1000.0, 700.0);
    main.update_transform(&Transform2D::identity());
    main.layout();
    assert!(
        main.dock_layout
            .detach_tab_by_key("hierarchy", Point::new(1100.0, 200.0))
    );
    let request = main.take_detach_requests().pop().expect("detach request");
    assert_eq!(request.tab.key, "hierarchy");

    let mut detached = main.detached_from(request.tab.clone(), 640.0, 480.0);
    detached.update_transform(&Transform2D::identity());
    detached.layout();
    assert_eq!(
        detached.dock_layout.get_active_panel_rects()[0].0,
        "hierarchy"
    );
    assert!(main.dock_layout.contains_tab_key("hierarchy"));
    let tab = request.tab.clone();
    let container = request.container.clone();
    main.commit_detach_request(request).unwrap();
    assert!(!main.dock_layout.contains_tab_key("hierarchy"));
    assert!(main.reattach_panel_in_container(tab, container).unwrap());
    assert!(main.dock_layout.contains_tab_key("hierarchy"));
    let hierarchy = main
        .dock_layout
        .panel_rect("hierarchy")
        .expect("hierarchy pane");
    let scene = main.dock_layout.panel_rect("scene").expect("scene pane");
    assert!(hierarchy.right() <= scene.x + 0.1);
}
