//! 按职责搬迁的既有工作台合同。
use super::fixture::*;
use super::*;
use crate::editor::workbench::tests::fixture::{
    menu_leaf_rect, menu_root_rect, reference_menu_workbench,
};

#[test]
fn runtime_preserves_menu_hover_overlay_and_click_state() {
    let mut runtime = UiRuntime::new(reference_menu_workbench(1000.0, 700.0));
    let file_rect = menu_root_rect(workbench(&mut runtime), "file");
    let file_point = Point::new(
        file_rect.x + file_rect.width / 2.0,
        file_rect.y + file_rect.height / 2.0,
    );

    runtime.dispatch_event(&UiEvent::pointer_move(file_point));
    let mut render = UIRenderContext::new_headless(1000, 700, Theme::light());
    runtime.render(&mut render);
    assert!(
        render
            .shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| {
                (entry.rect.x - file_rect.x).abs() <= 0.01
                    && (entry.rect.y - file_rect.y).abs() <= 0.01
                    && (entry.rect.width - file_rect.width).abs() <= 0.01
                    && (entry.rect.height - file_rect.height).abs() <= 0.01
            }),
        "菜单悬停态必须由持久组件绘制"
    );

    runtime.dispatch_event(&UiEvent::pointer_click(file_point));
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(
        workbench(&mut runtime)
            .state_snapshot()
            .open_menu
            .as_deref(),
        Some("file")
    );

    let item = menu_leaf_rect(workbench(&mut runtime), "file", "new_project_3d");
    let first_item = Point::new(item.x + item.width / 2.0, item.y + item.height / 2.0);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(first_item));
    assert!(outcome.consumed);
    assert_eq!(
        workbench(&mut runtime).take_host_commands()[0].key,
        "file/new_project_3d"
    );
    assert!(runtime.overlays().is_empty());
}

#[test]
fn menu_loses_visibility_on_outside_pointer_down() {
    let mut workbench = EditorWorkbench::new(1000.0, 700.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let menu = workbench.menu_bar_rect();
    workbench.handle_event(&UiEvent::pointer_click(Point::new(
        menu.x + 140.0,
        menu.y + 18.0,
    )));
    assert!(workbench.state_snapshot().open_menu.is_some());
    workbench.handle_event(&UiEvent::pointer_down(Point::new(800.0, 500.0)));
    assert_eq!(workbench.state_snapshot().open_menu, None);
}

#[test]
fn runtime_outside_dismissal_clears_workbench_menu_model_without_reopening() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    let file_point = Point::new(100.0, MENU_BAR_HEIGHT / 2.0);
    runtime.dispatch_event(&UiEvent::pointer_click(file_point));
    assert_eq!(runtime.overlays().len(), 1);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(800.0, 500.0)));
    assert!(outcome.consumed);
    assert!(runtime.overlays().is_empty());
    assert_eq!(workbench(&mut runtime).state_snapshot().open_menu, None);

    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(810.0, 510.0)));
    assert!(runtime.overlays().is_empty());
    assert_eq!(workbench(&mut runtime).state_snapshot().open_menu, None);
}

#[test]
fn runtime_menu_outside_click_does_not_affect_hierarchy_selection() {
    let mut runtime = UiRuntime::new(reference_menu_workbench(1000.0, 700.0));
    let file_rect = menu_root_rect(workbench(&mut runtime), "file");
    let file_point = Point::new(
        file_rect.x + file_rect.width / 2.0,
        file_rect.y + file_rect.height / 2.0,
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(file_point))
            .consumed
    );
    assert_eq!(runtime.overlays().len(), 1);

    let state = workbench(&mut runtime).state_snapshot();
    assert_eq!(state.open_menu, Some("file".to_string()));
    let before_selected = state.selected_entity_id.clone();
    let outside_point = Point::new(820.0, 540.0);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(outside_point));
    assert!(outcome.consumed);
    assert_eq!(workbench(&mut runtime).state_snapshot().open_menu, None);
    assert_eq!(
        workbench(&mut runtime).state_snapshot().selected_entity_id,
        before_selected
    );
    assert_eq!(workbench(&mut runtime).take_host_commands().len(), 0);
}

#[test]
fn runtime_outside_menu_pointer_click_is_consumed() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        100.0,
        MENU_BAR_HEIGHT / 2.0,
    )));

    let outside_point = Point::new(820.0, 540.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(outside_point))
            .consumed
    );
    assert_eq!(workbench(&mut runtime).state_snapshot().open_menu, None);
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn open_menu_consumes_dropdown_pointer_before_underlying_panels() {
    let mut workbench = reference_menu_workbench(1000.0, 700.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let menu = menu_root_rect(&mut workbench, "file");
    workbench.handle_event(&UiEvent::pointer_click(Point::new(
        menu.x + menu.width / 2.0,
        menu.y + menu.height / 2.0,
    )));
    assert_eq!(
        workbench.state_snapshot().open_menu.as_deref(),
        Some("file")
    );

    // 按实际宿主菜单模型定位“打开项目”；其区域覆盖工作台内容，只能触发菜单命令。
    let item = menu_leaf_rect(&mut workbench, "file", "open_project");
    let open_project = Point::new(item.x + item.width / 2.0, item.y + item.height / 2.0);
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_down(open_project)),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(open_project)),
        EventPropagation::Stop
    );
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "file/open_project");
    assert_eq!(workbench.state_snapshot().open_menu, None);
}

#[test]
fn open_project_menu_row_is_clickable_across_its_visible_width() {
    let mut runtime = UiRuntime::new(reference_menu_workbench(1000.0, 700.0));
    let file_rect = menu_root_rect(workbench(&mut runtime), "file");
    let file_point = Point::new(
        file_rect.x + file_rect.width / 2.0,
        file_rect.y + file_rect.height / 2.0,
    );
    runtime.dispatch_event(&UiEvent::pointer_click(file_point));

    let item = menu_leaf_rect(workbench(&mut runtime), "file", "open_project");
    let dropdown_right_edge = Point::new(
        file_rect.x + workbench(&mut runtime).menu.config.dropdown_width - 1.0,
        item.y + item.height / 2.0,
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(dropdown_right_edge))
            .consumed
    );
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(dropdown_right_edge));
    assert!(outcome.consumed);
    assert_eq!(
        workbench(&mut runtime).take_host_commands()[0].key,
        "file/open_project"
    );
    assert!(
        outcome
            .application_actions
            .iter()
            .any(|action| action.name == EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION)
    );
}
