use super::*;

#[test]
fn collapsed_bottom_tools_restore_below_scene_on_demand() {
    let mut profile = EditorWorkbenchProfile::default();
    profile.layout.start_bottom_panel_open = false;
    let mut workbench = EditorWorkbench::new_with_profile(1400.0, 900.0, profile);
    workbench.layout();

    assert!(
        workbench
            .all_panels()
            .iter()
            .all(|panel| panel.key != "console")
    );
    assert!(workbench.show_panel("console"));
    workbench.layout();

    let scene = workbench
        .dock_layout
        .panel_rect("scene")
        .expect("场景面板应存在");
    let console = workbench
        .dock_layout
        .panel_rect("console")
        .expect("诊断面板应恢复");
    assert!(console.y >= scene.bottom() - 0.01);

    assert!(workbench.show_panel("output_log"));
    assert!(
        workbench
            .all_panels()
            .iter()
            .any(|panel| panel.key == "output_log")
    );

    assert!(workbench.toggle_panel("console"));
    assert!(
        workbench
            .all_panels()
            .iter()
            .all(|panel| panel.key != "console")
    );
}
