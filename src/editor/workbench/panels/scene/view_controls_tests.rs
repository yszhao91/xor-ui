//! 领域显式隐藏视口模式切换后，绘制与命中使用相同空集合。
use super::*;
use crate::{
    EditorWorkbench, SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId, SemanticIcon,
};

#[test]
fn explicit_fixed_context_removes_controls_and_restores_them_after_leaving() {
    let workbench = EditorWorkbench::new(1000., 800.);
    let rect = Rect::new(0., 0., 800., 600.);
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        2
    );
    let mode = SceneEditModeId::new("test.fixed_context");
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(mode.clone(), "固定视口", SemanticIcon::Scene)
            .capabilities([SceneEditCapability::HIDE_VIEW_MODE_CONTROLS]),
    );
    workbench.enter_scene_edit_mode(mode);
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        0
    );
    workbench.exit_scene_edit_mode();
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        2
    );
}

#[test]
fn removed_control_coordinates_cannot_switch_view_and_sketch_context_still_can() {
    let workbench = EditorWorkbench::new(1000., 800.);
    let rect = Rect::new(0., 0., 800., 600.);
    let chip = workbench.read_state(|s| scene_view_controls(rect, s).next().unwrap().1);
    let mode = SceneEditModeId::new("test.fixed_context");
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(mode.clone(), "固定视口", SemanticIcon::Scene)
            .capabilities([SceneEditCapability::HIDE_VIEW_MODE_CONTROLS]),
    );
    workbench.enter_scene_edit_mode(mode);
    let point = Point::new(chip.x + chip.width * 0.5, chip.y + chip.height * 0.5);
    workbench.handle_scene_click(
        &mut crate::EventCtx::default(),
        &crate::UiEvent::pointer_click(point),
        rect,
    );
    assert_eq!(workbench.scene_view_mode(), SceneViewMode::ThreeD);
    workbench.exit_scene_edit_mode();
    workbench.enter_scene_edit_mode(SceneEditModeId::SKETCH);
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        2
    );
}
