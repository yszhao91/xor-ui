//! 默认工作空间、资源空态的真实布局和操作合同。
use super::*;
use crate::editor::workbench::layout as workbench_layout;

#[test]
fn window_reset_menu_restores_layout_without_creating_a_command_named_panel() {
    fn menu() -> Vec<MenuItem> {
        vec![
            MenuItem::new("window", "窗口")
                .width(64.0)
                .children(vec![MenuItem::new("reset_layout", "恢复默认布局")]),
        ]
    }
    // 原生adapter松开合成为Click；另覆盖独立Up再Click的嵌入事件合同。
    for explicit_up in [false, true] {
        let mut workbench = EditorWorkbench::new_with_profile(
            1280.0,
            800.0,
            EditorWorkbenchProfile {
                menu_factory: Some(menu),
                ..EditorWorkbenchProfile::default()
            },
        );
        assert!(workbench.toggle_panel("hierarchy"));
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        let root = workbench.menu.command_rect("window").unwrap();
        let mut runtime = crate::UiRuntime::new(workbench);
        let mut context = UIRenderContext::new_headless(1280, 800, crate::Theme::light());
        runtime.render(&mut context);
        let point = Point::new(root.x + root.width / 2.0, root.y + root.height / 2.0);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        if explicit_up {
            runtime.dispatch_event(&UiEvent::pointer_up(point));
        }
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        runtime.render(&mut context);
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        let reset = workbench.menu.command_rect("window/reset_layout").unwrap();
        let point = Point::new(reset.x + reset.width / 2.0, reset.y + reset.height / 2.0);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        runtime.render(&mut context);
        if explicit_up {
            runtime.dispatch_event(&UiEvent::pointer_up(point));
        }
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert!(workbench.dock_layout.contains_tab_key("hierarchy"));
        assert!(!workbench.dock_layout.contains_tab_key("reset_layout"));
        assert!(workbench.take_host_commands().is_empty());
    }
}

#[test]
fn workspace_presentation_keeps_viewport_center_and_readable_asset_previews() {
    for (width, height) in [(1440.0, 900.0), (1280.0, 800.0), (1024.0, 768.0)] {
        let mut workbench = EditorWorkbench::new(width, height);
        workbench.layout();
        let hierarchy = workbench.dock_layout.panel_rect("hierarchy").unwrap();
        let inspector = workbench.dock_layout.panel_rect("inspector").unwrap();
        let scene = workbench.dock_layout.panel_rect("scene").unwrap();
        let project = workbench.dock_layout.panel_rect("project").unwrap();
        assert!(hierarchy.width <= 232.01 && inspector.width <= 336.01);
        assert!(scene.width > hierarchy.width && scene.width > inspector.width);
        assert!((project.x - scene.x).abs() < 0.01 && (project.width - scene.width).abs() < 0.01);
        assert!(scene.height > project.height);
        let content = workbench_layout::dock_content_rect(project);
        let search = workbench_layout::project_search_rect(content);
        let chips = workbench_layout::project_filter_rects(content);
        for (_, chip) in &chips {
            assert!(chip.y >= search.bottom() || chip.x >= search.right());
        }
        let tiles = workbench_layout::project_asset_tile_rects(content);
        assert!(
            tiles.len() >= workbench_layout::project_tile_columns(content),
            "{width}x{height}: {content:?}"
        );
        if width >= 1280.0 {
            assert!(
                tiles.iter().all(|tile| tile.height >= 132.0),
                "{width}x{height}: {content:?}, assets={:?}",
                workbench_layout::project_assets_rect(content)
            );
        } else {
            // 小屏过滤换行后仍保留可读条目，不把预览文字挤进不足132px的卡片。
            assert!(tiles.iter().all(|tile| tile.height >= 56.0));
        }
        let footer = workbench_layout::project_footer_rect(content);
        assert!(tiles.iter().all(|tile| tile.bottom() < footer.y));
        assert!(workbench.all_panels().iter().all(|tab| !tab.closable));
        let center_ratio = workbench.dock_layout.split_ratio("center");
        let bottom_container = workbench
            .dock_layout
            .panel("project")
            .unwrap()
            .container
            .clone();
        // KeepHidden收拢几何，保留原底部槽和比例；重新打开不得另造分割树。
        for key in ["project", "console", "output_log", "ai_assistant"] {
            assert!(workbench.toggle_panel(key));
        }
        let empty = workbench.dock_layout.panel("project").unwrap();
        assert!(empty.tabs.is_empty());
        assert_eq!(empty.container, &bottom_container);
        assert_eq!(empty.container.empty, crate::DockEmptyBehavior::KeepHidden);
        assert!(!empty.has_geometry());
        assert!(!workbench.dock_layout.is_panel_visible("project"));
        assert!(workbench.dock_layout.panel_rect("project").is_none());
        assert_eq!(workbench.dock_layout.split_ratio("center"), center_ratio);
        let expanded_scene = workbench.dock_layout.panel_rect("scene").unwrap();
        assert!(expanded_scene.height > scene.height);
        assert_eq!(
            (expanded_scene.x, expanded_scene.width),
            (scene.x, scene.width)
        );
        assert!(workbench.apply_ui_command(&EditorWorkbenchCommand::new("window/show/project")));
        assert!(workbench.dock_layout.contains_tab_key("project"));
        assert_eq!(
            workbench.dock_layout.panel_for_tab("project").as_deref(),
            Some("project")
        );
        assert_eq!(workbench.dock_layout.panel_rect("project"), Some(project));
        assert_eq!(workbench.dock_layout.panel_rect("scene"), Some(scene));
        assert_eq!(workbench.dock_layout.split_ratio("center"), center_ratio);
        assert_eq!(
            workbench.dock_layout.panel("project").unwrap().container,
            &bottom_container
        );
    }
}

#[test]
fn workspace_presentation_empty_asset_buttons_submit_original_host_commands() {
    let mut workbench = EditorWorkbench::new(1280.0, 800.0);
    workbench.layout();
    let area = workbench_layout::project_assets_rect(workbench.project_content_rect().unwrap());
    let buttons = panels::project_empty_buttons(area);
    assert_eq!(buttons.len(), 2);
    let mut ctx = UIRenderContext::new_headless(1280, 800, crate::Theme::light());
    for (key, mut button) in buttons {
        Component::render(&mut button, &mut ctx);
        let rect = button
            .transform()
            .local_rect_to_world(button.local_bounds());
        assert!(rect.x >= area.x && rect.right() <= area.right());
        assert!(rect.y >= area.y && rect.bottom() <= area.bottom());
        assert_eq!(
            workbench.handle_event(&UiEvent::pointer_click(Point::new(
                rect.x + rect.width / 2.0,
                rect.y + rect.height / 2.0
            ))),
            EventPropagation::Stop
        );
        assert_eq!(
            workbench.take_host_commands(),
            [EditorWorkbenchCommand::new(key)]
        );
    }
}
