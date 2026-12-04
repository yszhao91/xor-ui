//! 侧栏与顶部共享场景工具、宿主资格和原命令入口。
use super::*;
use crate::core::{EventCtx, PointerButton, PointerPhase};

fn point(workbench: &EditorWorkbench, key: &str) -> Point {
    let rect = workbench.sidebar_toolbar.item_rect(key).unwrap();
    let (x, y) = workbench
        .sidebar_toolbar
        .transform
        .local_to_world(rect.x + 5.0, rect.y + 5.0);
    Point::new(x, y)
}

#[test]
fn sidebar_and_top_share_selection_and_do_not_intercept_hidden_sidebar() {
    let profile = EditorWorkbenchProfile {
        sidebar_toolbar_keys: &["select", "move"],
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1024.0, 768.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut ctx = EventCtx::default();
    let click = UiEvent::pointer_click(point(&workbench, "select"));
    assert_eq!(
        Component::handle_event(&mut workbench, &mut ctx, &click),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, SceneToolMode::Select);
    assert!(
        workbench
            .toolbar
            .items
            .iter()
            .find(|item| item.key == "select")
            .unwrap()
            .active
    );
    assert!(
        workbench
            .sidebar_toolbar
            .items
            .iter()
            .find(|item| item.key == "select")
            .unwrap()
            .active
    );
    assert_eq!(workbench.dock_bounds().x, workbench.sidebar_rect().right());
    workbench.set_size(600.0, 600.0);
    assert_eq!(workbench.sidebar_rect().width, 0.0);
    assert_eq!(
        workbench.dispatch_sidebar_event(&mut ctx, &click),
        EventPropagation::Continue
    );
}

#[test]
fn closing_menu_consumes_the_whole_gesture_before_underlying_sidebar() {
    for with_up in [false, true] {
        let profile = EditorWorkbenchProfile {
            sidebar_toolbar_keys: &["select"],
            ..Default::default()
        };
        let mut runtime =
            crate::UiRuntime::new(EditorWorkbench::new_with_profile(1024.0, 768.0, profile));
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        let target = point(workbench, "select");
        let initial = workbench.state_snapshot().scene_tool;
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
            100.0,
            MENU_BAR_HEIGHT / 2.0,
        )));
        assert!(!runtime.overlays().is_empty());
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_down(target))
                .consumed
        );
        if with_up {
            assert!(
                runtime
                    .dispatch_event(&UiEvent::pointer_up(target))
                    .consumed
            );
        }
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_click(target))
                .consumed
        );
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert_eq!(
            workbench.state_snapshot().scene_tool,
            initial,
            "关闭菜单不能顺便切换工具"
        );
        assert!(runtime.overlays().is_empty());
        runtime.dispatch_event(&UiEvent::pointer_down(target));
        runtime.dispatch_event(&UiEvent::pointer_click(target));
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert_eq!(
            workbench.state_snapshot().scene_tool,
            SceneToolMode::Select,
            "下一次独立点击必须正常执行"
        );
    }
}

#[test]
fn sidebar_hover_is_cleared_when_pointer_leaves_or_an_overlay_opens() {
    let mut workbench = EditorWorkbench::new_with_profile(
        1024.0,
        768.0,
        EditorWorkbenchProfile {
            sidebar_toolbar_keys: &["select"],
            ..Default::default()
        },
    );
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let event = UiEvent::pointer(
        point(&workbench, "select"),
        PointerButton::Left,
        PointerPhase::Move,
    );
    let mut ctx = EventCtx::default();
    workbench.dispatch_toolbar_event(&mut ctx, &event);
    assert_eq!(workbench.sidebar_toolbar.hovered_key(), Some("select"));
    workbench.reconcile_toolbar_hover(
        &mut ctx,
        Some(&UiEvent::pointer(
            Point::new(800.0, 500.0),
            PointerButton::Left,
            PointerPhase::Move,
        )),
    );
    assert_eq!(workbench.sidebar_toolbar.hovered_key(), None);
}

#[path = "popup_anchor_tests.rs"]
mod popup_anchor_tests;
