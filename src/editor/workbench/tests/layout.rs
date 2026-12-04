//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::core::Theme;

#[test]
fn editor_workbench_layout_matches_expected_panel_structure() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.layout();

    let dock_bounds = EditorWorkbench::dock_bounds_for_size(980.0, 640.0);
    let rects = workbench
        .dock_layout
        .get_panel_rects()
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();

    assert_eq!(rects.len(), 4);

    for panel in ["hierarchy", "scene", "project", "inspector"] {
        let rect = rects
            .get(panel)
            .copied()
            .unwrap_or_else(|| panic!("missing panel rect for {panel}"));
        assert!(
            rect.width > 0.0 && rect.height > 0.0,
            "{panel} has non-positive rect {rect:?}"
        );
        assert_rect_within(panel, dock_bounds, rect);
    }

    let hierarchy = rects["hierarchy"];
    let scene = rects["scene"];
    let project = rects["project"];
    let inspector = rects["inspector"];

    assert!(
        inspector.width >= 268.0,
        "standard inspector must retain a professional editing width: {inspector:?}"
    );
    assert!(
        hierarchy.width >= 176.0,
        "standard hierarchy must retain a readable tree width: {hierarchy:?}"
    );
    assert!(hierarchy.x < scene.x);
    assert!(scene.x < inspector.x);
    assert!(scene.y < project.y);
    assert_close("project fills center x", project.x, scene.x);
    assert_close("project fills center width", project.width, scene.width);
    assert_eq!(workbench.all_panels().len(), 7);
    assert!(workbench.console_content_rect().is_none());
    assert!(workbench.activate_panel_tab("console"));
    let console = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "console")
        .unwrap()
        .1;
    assert_eq!(console, project);

    let status = workbench.status_bar_rect();
    assert_close(
        "dock bottom touches status bar",
        dock_bounds.bottom(),
        status.y,
    );
    for (panel, rect) in &rects {
        assert!(
            rect.bottom() <= status.y + 0.01,
            "{panel} panel overlaps status bar: panel={rect:?}, status={status:?}"
        );
    }
}

#[test]
fn editor_workbench_clamps_small_viewport_to_stable_minimums() {
    let mut workbench = reference_workbench(240.0, 420.0);
    workbench.layout();

    let bounds = workbench.local_bounds();
    let dock_bounds = workbench.dock_layout.bounds;

    assert_close("workbench min width", bounds.width, 320.0);
    assert_close("workbench min height", bounds.height, MIN_WORKBENCH_HEIGHT);
    assert_close("dock width follows clamped width", dock_bounds.width, 320.0);
    assert!(dock_bounds.height >= 240.0);

    for (panel, rect) in workbench.dock_layout.get_panel_rects() {
        assert!(
            rect.width > 0.0 && rect.height > 0.0,
            "{panel} has invalid rect on clamped viewport {rect:?}"
        );
        assert_rect_within(&panel, dock_bounds, rect);
    }
    assert_eq!(
        workbench
            .dock_layout
            .panel_tab_keys("scene")
            .expect("compact scene tab host"),
        vec!["scene".to_string(), "hierarchy".to_string()]
    );
    assert_eq!(
        workbench
            .dock_layout
            .panel_tab_keys("project")
            .expect("compact project tab host"),
        vec![
            "project".to_string(),
            "console".to_string(),
            "output_log".to_string(),
            "ai_assistant".to_string(),
        ]
    );
}

#[test]
fn editor_workbench_chrome_respects_world_transform() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.transform_mut().set_position(120.0, 200.0);
    workbench.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(1200, 1000, Theme::light());
    workbench.render(&mut ctx);

    let chrome_rects = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .map(|entry| entry.rect)
        .collect::<Vec<_>>();

    assert!(
        chrome_rects.iter().any(|rect| {
            (rect.x - 120.0).abs() <= 0.01
                && (rect.y - 200.0).abs() <= 0.01
                && (rect.width - 980.0).abs() <= 0.01
                && (rect.height - MENU_BAR_HEIGHT).abs() <= 0.01
        }),
        "menu bar did not render at transformed workbench origin: {chrome_rects:?}"
    );
    assert!(
        chrome_rects.iter().any(|rect| {
            (rect.x - 120.0).abs() <= 0.01
                && (rect.y - (200.0 + 640.0 - STATUS_BAR_HEIGHT)).abs() <= 0.01
                && (rect.width - 980.0).abs() <= 0.01
                && (rect.height - STATUS_BAR_HEIGHT).abs() <= 0.01
        }),
        "status bar did not render at transformed workbench bottom: {chrome_rects:?}"
    );
    assert!(
        !chrome_rects
            .iter()
            .any(|rect| rect.x.abs() <= 0.01 && rect.y.abs() <= 0.01),
        "workbench chrome leaked into window origin: {chrome_rects:?}"
    );

    let dock = EditorWorkbench::dock_bounds_for_size(980.0, 640.0);
    let dock_tab_color = Theme::light().colors.component;
    let dock_tab_rects = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| entry.color == dock_tab_color)
        .map(|entry| entry.rect)
        .collect::<Vec<_>>();

    assert!(
        dock_tab_rects.iter().any(|rect| {
            (rect.x - 120.0).abs() <= 0.01 && (rect.y - (200.0 + dock.y)).abs() <= 0.01
        }),
        "dock tab bar did not render at transformed dock origin: {dock_tab_rects:?}"
    );
    assert!(
        !dock_tab_rects
            .iter()
            .any(|rect| rect.x.abs() <= 0.01 && (rect.y - dock.y).abs() <= 0.01),
        "dock tab bar leaked into local/untransformed origin: {dock_tab_rects:?}"
    );
}
