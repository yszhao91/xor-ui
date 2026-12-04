//! 工作台真实Input搜索/命令入口的拖选，Dock与面板操作不能夺取文字捕获。
use super::{fixture::*, *};
use crate::{Theme, UIRenderContext, UiRuntime};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn actual_workbench_search_and_console_inputs_drag_select_without_dock_or_asset_drag() {
    for panel in ["project", "hierarchy", "console"] {
        let mut workbench = reference_workbench(1200.0, 780.0);
        workbench.activate_panel_tab(panel);
        workbench.layout();
        workbench.update_transform(&Transform2D::identity());
        let active = workbench
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == panel)
            .unwrap_or_else(|| panic!("{panel}: 测试必须装配可见的实际面板"));
        let content = EditorWorkbench::dock_content_rect(active.1);
        workbench.with_state(|s| match panel {
            "project" => s.project_search.set_value("A你BC"),
            "hierarchy" => s.hierarchy_search.set_value("A你BC"),
            _ => s.console_input.set_value("A你BC"),
        });
        let mut runtime = UiRuntime::new(workbench);
        runtime.render(&mut UIRenderContext::new_headless(
            1200,
            780,
            Theme::light(),
        ));
        let workbench = root(&mut runtime);
        let parent = workbench.transform.clone();
        let (id, rect) = workbench.read_state(|s| {
            let input = match panel {
                "project" => &s.project_search,
                "hierarchy" => &s.hierarchy_search,
                _ => &s.console_input,
            };
            let local = input.transform().local_transform;
            let bounds = input.local_bounds();
            let drawn = parent.local_rect_to_world(Rect::new(
                local.m13,
                local.m23,
                bounds.width,
                bounds.height,
            ));
            let world = input.transform().local_rect_to_world(bounds);
            for (actual, expected) in [
                (world.x, drawn.x),
                (world.y, drawn.y),
                (world.width, drawn.width),
                (world.height, drawn.height),
            ] {
                assert!(
                    (actual - expected).abs() <= 0.001,
                    "{panel}: 首次render的世界缓存 {world:?} 必须与实际绘制 {drawn:?}一致"
                );
            }
            (input.id(), world)
        });
        assert!(
            rect.width > 0.0 && rect.height > 0.0,
            "{panel}: 未绘制有效Input {rect:?}"
        );
        assert!(
            content.contains(Point::new(
                rect.x + rect.width / 2.0,
                rect.y + rect.height / 2.0
            )),
            "{panel}: 已绘制Input {rect:?}必须位于活动内容 {content:?}"
        );
        let start = Point::new(rect.x + 1.0, rect.y + rect.height / 2.0);
        runtime.dispatch_event(&UiEvent::pointer_click(start));
        assert_eq!(
            runtime.focused(),
            Some(id),
            "{panel}: 点击实际已绘制Input {rect:?} at {start:?}"
        );
        let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
        assert_eq!(
            down.pointer_capture,
            Some(id),
            "{panel}: Down {rect:?} at {start:?}"
        );
        assert_eq!(down.focused, Some(id), "{panel}: Down不能失焦 {rect:?}");
        let end = Point::new(rect.right() + 700.0, rect.bottom() + 100.0);
        runtime.dispatch_event(&UiEvent::pointer_move(end));
        let up = runtime.dispatch_event(&UiEvent::pointer_up(end));
        assert!(up.pointer_capture.is_none());
        assert_eq!(up.focused, Some(id));
        let workbench = root(&mut runtime);
        workbench.read_state(|s| {
            let input = match panel {
                "project" => &s.project_search,
                "hierarchy" => &s.hierarchy_search,
                _ => &s.console_input,
            };
            assert_eq!(input.selected_text().as_deref(), Some("A你BC"));
            assert_eq!(input.value(), "A你BC");
            assert!(s.asset_drag.is_none());
            assert!(s.hierarchy_drag.is_none());
        });
        assert!(!workbench.dock_layout.is_dragging_panel());
        assert!(!workbench.dock_layout.is_resizing_split());
        assert!(workbench.take_host_commands().is_empty());
    }
}

fn inline_input(workbench: &EditorWorkbench) -> (crate::ComponentId, Rect, Option<String>, String) {
    workbench.with_state(|state| {
        let mut result = None;
        state
            .selected_inspector_mut()
            .visit_children_mut(&mut |child| {
                if let Some(grid) = child.as_any_mut().downcast_mut::<crate::PropertyGrid>() {
                    grid.visit_children_mut(&mut |child| {
                        if let Some(input) = child.as_any_mut().downcast_mut::<crate::Input>() {
                            result = Some((
                                input.id(),
                                input.transform().local_rect_to_world(input.local_bounds()),
                                input.selected_text(),
                                input.value().to_string(),
                            ));
                        }
                    });
                }
            });
        result.expect("原Inspector必须保留动态内联Input")
    })
}
#[test]
fn actual_workbench_inline_vector_drag_hands_focus_to_input_without_history_or_dock_changes() {
    let mut workbench = reference_workbench(1200.0, 780.0);
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let source = workbench.read_state(|s| s.selected_inspector().value("position").cloned());
    let history = workbench.read_state(|s| s.selected_inspector().session().can_undo());
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    let axis = root(&mut runtime).read_state(|s| {
        crate::general::property_grid::test_geometry::vector_axis_world_rect(
            s.selected_inspector().property_grid(),
            "position",
            0,
        )
    });
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        axis.x + axis.width / 2.0,
        axis.y + axis.height / 2.0,
    )));
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    let (id, rect, _, text) = inline_input(root(&mut runtime));
    let point = Point::new(rect.x + 1.0, rect.y + rect.height / 2.0);
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(down.focused, Some(id));
    assert_eq!(down.pointer_capture, Some(id));
    let outside = Point::new(rect.right() + 600.0, rect.bottom() + 100.0);
    runtime.dispatch_event(&UiEvent::pointer_move(outside));
    let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(id));
    assert_eq!(inline_input(root(&mut runtime)).2, Some(text));
    let workbench = root(&mut runtime);
    assert_eq!(
        workbench.read_state(|s| s.selected_inspector().value("position").cloned()),
        source
    );
    assert_eq!(
        workbench.read_state(|s| s.selected_inspector().session().can_undo()),
        history
    );
    assert!(!workbench.dock_layout.is_dragging_panel());
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn hierarchy_search_first_render_world_geometry_tracks_translated_workbench_parent() {
    let mut workbench = reference_workbench(1200.0, 780.0);
    workbench.transform.set_position(45.0, 65.0);
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    workbench.with_state(|s| s.hierarchy_search.set_value("A你BC"));
    let parent = workbench.transform.clone();
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1320,
        900,
        Theme::light(),
    ));
    let (id, world) = root(&mut runtime).read_state(|s| {
        let input = &s.hierarchy_search;
        let local = input.transform().local_transform;
        let bounds = input.local_bounds();
        let expected = parent.local_rect_to_world(Rect::new(
            local.m13,
            local.m23,
            bounds.width,
            bounds.height,
        ));
        let actual = input.transform().local_rect_to_world(bounds);
        for (actual, expected) in [(actual.x, expected.x), (actual.y, expected.y)] {
            assert!(
                (actual - expected).abs() <= 0.001,
                "首次render必须包含父层位移"
            );
        }
        (input.id(), actual)
    });
    let point = Point::new(world.x + 1.0, world.y + world.height / 2.0);
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(down.focused, Some(id));
    assert_eq!(down.pointer_capture, Some(id));
    let end = Point::new(world.right() + 700.0, world.bottom() + 200.0);
    runtime.dispatch_event(&UiEvent::pointer_move(end));
    runtime.dispatch_event(&UiEvent::pointer_up(end));
    assert_eq!(
        root(&mut runtime)
            .read_state(|s| s.hierarchy_search.selected_text())
            .as_deref(),
        Some("A你BC")
    );
}
