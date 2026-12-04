//! 原Runtime真实Chat拖动与保留空Sidebar；同一探针可挂原基线Before。
use super::view_regions::ViewRegion;
use super::*;
#[path = "container_runtime_tests/fixture.rs"]
mod fixture;
use fixture::*;
fn drag(runtime: &mut crate::UiRuntime, key: &str, point: Point) {
    assert!(wb(runtime).show_panel_raw(key));
    render(runtime);
    let header = wb(runtime).dock_layout.tab_header_rect(key).unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        header.x + 8.,
        header.y + 12.,
    )));
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    render(runtime);
}
#[test]
fn dock_region_before_chat_drag_does_not_reclassify_sidebar_or_rebuild_authors() {
    let mut runtime = fixture();
    let original = snapshots(&mut runtime);
    let left = group(&mut runtime, "explorer");
    let bounds = wb(&mut runtime).dock_layout.panel_rect(&left).unwrap();
    drag(
        &mut runtime,
        "chat:one",
        Point::new(bounds.x + 50., bounds.y + 150.),
    );
    assert_eq!(group(&mut runtime, "chat:one"), left);
    assert_eq!(
        wb(&mut runtime).view_region("chat:one"),
        ViewRegion::PrimarySidebar
    );
    let keys = wb(&mut runtime).dock_layout.panel_tab_keys(&left).unwrap();
    for key in keys.into_iter().filter(|key| key != "chat:one") {
        wb(&mut runtime).dock_layout.close_tab_by_key(&key);
    }
    render(&mut runtime);
    assert_eq!(
        wb(&mut runtime).view_region("chat:one"),
        ViewRegion::PrimarySidebar
    );
    assert_eq!(snapshots(&mut runtime), original);
    assert!(
        wb(&mut runtime)
            .sidebar_tabs_keys
            .iter()
            .any(|key| key == "chat:one")
    );
}
#[test]
fn dock_region_before_empty_sidebar_remains_real_container_and_drag_restores_its_ratio() {
    let mut runtime = fixture();
    let original = snapshots(&mut runtime);
    let id = group(&mut runtime, "explorer");
    let bounds = wb(&mut runtime).dock_layout.panel_rect(&id).unwrap();
    let keys = wb(&mut runtime).dock_layout.panel_tab_keys(&id).unwrap();
    for key in keys {
        wb(&mut runtime).dock_layout.close_tab_by_key(&key);
    }
    assert!(
        wb(&mut runtime)
            .dock_layout
            .root
            .as_ref()
            .unwrap()
            .find_node(&id)
            .is_some()
    );
    assert!(wb(&mut runtime).dock_layout.panel_rect(&id).is_none());
    let dock_bounds = wb(&mut runtime).dock_bounds();
    drag(
        &mut runtime,
        "chat:one",
        Point::new(dock_bounds.x - 10., dock_bounds.y + 150.),
    );
    assert_eq!(group(&mut runtime, "chat:one"), id);
    assert_eq!(wb(&mut runtime).dock_layout.panel_rect(&id), Some(bounds));
    assert_eq!(snapshots(&mut runtime), original);
}
