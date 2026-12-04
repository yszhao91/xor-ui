//! 按职责搬迁的既有工作台合同。
use super::fixture::*;
use super::*;

fn hierarchy_body_point(runtime: &mut UiRuntime) -> Point {
    workbench(runtime).layout();
    let rect = workbench(runtime)
        .dock_layout
        .panel_rect("hierarchy")
        .unwrap();
    let tree = crate::editor::workbench::layout::hierarchy_tree_rect(
        EditorWorkbench::dock_content_rect(rect),
    );
    Point::new(tree.x + 20.0, tree.y + 20.0)
}

#[test]
fn runtime_context_menu_close_from_click_outside_menu_and_no_underlying_hit() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    // 搜索框现在拥有文本菜单，原对象菜单合同明确在层级正文上执行。
    let hierarchy = hierarchy_body_point(&mut runtime);
    runtime.dispatch_event(&right_down(hierarchy));
    runtime.dispatch_event(&right_click(hierarchy));
    assert!(workbench(&mut runtime).context_menu.is_open());

    let before_selected = workbench(&mut runtime)
        .state_snapshot()
        .selected_entity_id
        .clone();
    let outside = Point::new(820.0, 540.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(outside))
            .consumed,
        "click outside context menu should be consumed"
    );

    assert!(!workbench(&mut runtime).context_menu.is_open());
    let after_selected = workbench(&mut runtime).state_snapshot().selected_entity_id;
    assert_eq!(before_selected, after_selected);
    assert_eq!(workbench(&mut runtime).take_host_commands(), Vec::new());
}

#[test]
fn runtime_context_menu_close_from_down_outside_and_stays_immune_to_host_commands() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    let hierarchy = hierarchy_body_point(&mut runtime);
    runtime.dispatch_event(&right_down(hierarchy));
    runtime.dispatch_event(&right_click(hierarchy));
    assert!(workbench(&mut runtime).context_menu.is_open());

    let before_selected = workbench(&mut runtime)
        .state_snapshot()
        .selected_entity_id
        .clone();
    let outside = Point::new(820.0, 540.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(outside))
            .consumed,
        "down outside context menu should be consumed"
    );
    assert!(!workbench(&mut runtime).context_menu.is_open());

    runtime.dispatch_event(&UiEvent::pointer_click(outside));
    assert_eq!(
        workbench(&mut runtime).state_snapshot().selected_entity_id,
        before_selected
    );
    assert_eq!(workbench(&mut runtime).take_host_commands().len(), 0);
}
