//! 原层级hover只由本宿主Move/Leave负责；此测试不假设原生物理鼠标事件顺序。
use super::{fixture::*, *};

pub(super) fn hovered_pair() -> (UiRuntime, UiRuntime) {
    let mut workbench = super::super::fixture::reference_workbench(1200.0, 760.0);
    workbench.activate_panel_tab("hierarchy");
    let (mut source, target) = pair(workbench);
    let rect = content(&mut source, "hierarchy");
    let row = root(&mut source).read_state(|s| {
        EditorWorkbench::hierarchy_tree_for_state(rect, s)
            .row_rect_for_key("terrain_chunk_00")
            .unwrap()
    });
    source.dispatch_event(&UiEvent::pointer_move(Point::new(
        row.x + row.width * 0.5,
        row.y + row.height * 0.5,
    )));
    assert_eq!(
        root(&mut source)
            .read_state(|s| s.hovered_entity_id.clone())
            .as_deref(),
        Some("terrain_chunk_00")
    );
    (source, target)
}
pub(super) fn leave(runtime: &mut UiRuntime) {
    runtime.dispatch_event(&UiEvent::pointer(
        Point::new(-1.0, -1.0),
        crate::PointerButton::Left,
        crate::PointerPhase::Leave,
    ));
}
#[test]
fn before_foreign_text_move_does_not_clear_original_hierarchy_hover() {
    let (mut source, mut target) = hovered_pair();
    foreign_move(&mut target);
    assert_eq!(
        root(&mut source)
            .read_state(|s| s.hovered_entity_id.clone())
            .as_deref(),
        Some("terrain_chunk_00")
    );
    leave(&mut source);
    assert!(root(&mut source).read_state(|s| s.hovered_entity_id.is_none()));
}
#[test]
fn before_foreign_text_leave_does_not_clear_original_hierarchy_hover() {
    let (mut source, mut target) = hovered_pair();
    leave(&mut target);
    assert_eq!(
        root(&mut source)
            .read_state(|s| s.hovered_entity_id.clone())
            .as_deref(),
        Some("terrain_chunk_00")
    );
    leave(&mut source);
    assert!(root(&mut source).read_state(|s| s.hovered_entity_id.is_none()));
}
