//! 回收模式控件条时，真实渲染视口与生产指针、拖放路由必须同时更新。
use super::*;
use crate::{
    EditorAsset, EditorAssetDropRequest, EditorAssetKind, EditorAssetModel, EditorWorkbench,
    EditorWorkbenchProfile, SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId,
    SemanticIcon, Theme, Transform2D, UiEvent, UiRuntime,
};

fn fixture() -> EditorWorkbench {
    let mut profile = EditorWorkbenchProfile::default();
    profile.scene.show_reference_overlay = false;
    profile.scene.show_three_d_horizon = false;
    let mut workbench = EditorWorkbench::new_with_profile(1200., 800., profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench
}

fn enter_full_canvas(workbench: &EditorWorkbench) {
    let mode = SceneEditModeId::new("test.full_canvas");
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(mode.clone(), "直接上下文", SemanticIcon::Scene)
            .capabilities([SceneEditCapability::HIDE_VIEW_MODE_CONTROLS]),
    );
    workbench.enter_scene_edit_mode(mode);
}

fn content(workbench: &EditorWorkbench) -> Rect {
    EditorWorkbench::dock_content_rect(workbench.dock_layout.panel_rect("scene").unwrap())
}

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

#[test]
fn full_canvas_reclaims_entire_header_and_restores_regular_and_sketch_layout() {
    let workbench = fixture();
    let rect = Rect::new(13., 17., 640., 480.);
    let legacy = Rect::new(13., 49., 640., 448.);
    assert_eq!(
        workbench.read_state(|s| scene_viewport_rect(rect, s)),
        legacy
    );
    enter_full_canvas(&workbench);
    assert_eq!(workbench.read_state(|s| scene_viewport_rect(rect, s)), rect);
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        0
    );
    let tiny = Rect::new(13., 17., 80., 12.);
    assert_eq!(workbench.read_state(|s| scene_viewport_rect(tiny, s)), tiny);
    workbench.exit_scene_edit_mode();
    assert_eq!(
        workbench.read_state(|s| scene_viewport_rect(rect, s)),
        legacy
    );
    workbench.enter_scene_edit_mode(SceneEditModeId::SKETCH);
    assert_eq!(
        workbench.read_state(|s| scene_viewport_rect(rect, s)),
        legacy
    );
    assert_eq!(
        workbench.read_state(|s| scene_view_controls(rect, s).count()),
        2
    );
}

#[test]
fn full_canvas_real_render_and_top_edge_pointer_share_one_rect_at_each_scale() {
    for theme in [Theme::dark(), Theme::light()] {
        for scale in [1., 1.5, 2.] {
            let mut workbench = fixture();
            let offset = Point::new(113., 137.);
            workbench.transform_mut().set_position(offset.x, offset.y);
            workbench.update_transform(&Transform2D::identity());
            enter_full_canvas(&workbench);
            workbench.layout();
            let content = content(&workbench);
            let canvas_id = workbench.with_scene_canvas_mut(|canvas| {
                canvas.config_mut().scale_factor = scale;
                canvas.component_id()
            });
            let mut runtime = UiRuntime::new(workbench);
            runtime.render(&mut UIRenderContext::new_headless(
                1500,
                1100,
                theme.clone(),
            ));
            // 读取真实工作台渲染后的外部Canvas请求，不能用待测布局函数生成oracle。
            let viewport =
                root(&mut runtime).with_scene_canvas_mut(|canvas| canvas.last_viewport().unwrap());
            assert_eq!(
                viewport.local_rect,
                Rect::new(0., 0., content.width, content.height)
            );
            assert_eq!(
                viewport.world_rect,
                Rect::new(
                    content.x + offset.x,
                    content.y + offset.y,
                    content.width,
                    content.height
                )
            );
            assert_eq!(viewport.pixel_width, (content.width * scale).round() as u32);
            assert_eq!(
                viewport.pixel_height,
                (content.height * scale).round() as u32
            );
            let world = Point::new(
                content.x + content.width * 0.25 + offset.x,
                content.y + 4. + offset.y,
            );
            assert!(
                runtime
                    .dispatch_event(&UiEvent::pointer_down(world))
                    .consumed
            );
            assert_eq!(runtime.focused(), Some(canvas_id));
            assert_eq!(runtime.pointer_capture(), Some(canvas_id));
            let pointer = root(&mut runtime)
                .with_scene_canvas_mut(|canvas| canvas.last_pointer_event().unwrap());
            assert_eq!(pointer.phase, crate::CanvasPointerPhase::Down);
            near(pointer.local_position.x, content.width * 0.25);
            near(pointer.local_position.y, 4.);
            near(pointer.normalized_position.x, 0.25);
            near(pointer.normalized_position.y, 4. / content.height);
            runtime.dispatch_event(&UiEvent::pointer_up(world));
            runtime.dispatch_event(&UiEvent::pointer_click(world));
            assert!(runtime.pointer_capture().is_none());
            assert_eq!(root(&mut runtime).scene_view_mode(), SceneViewMode::ThreeD);
        }
    }
}

#[test]
fn visible_header_still_excludes_canvas_pointer_after_actual_render() {
    let workbench = fixture();
    let content = content(&workbench);
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(1200, 800, Theme::dark()));
    let viewport =
        root(&mut runtime).with_scene_canvas_mut(|canvas| canvas.last_viewport().unwrap());
    assert_eq!(
        viewport.world_rect,
        Rect::new(
            content.x,
            content.y + 32.,
            content.width,
            content.height - 32.
        )
    );
    let point = Point::new(content.x + content.width * 0.25, content.y + 4.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(
        root(&mut runtime).with_scene_canvas_mut(|canvas| canvas.last_pointer_event().is_none())
    );
}

#[test]
fn asset_drop_in_reclaimed_header_uses_full_canvas_normalized_position() {
    let mut workbench = fixture();
    enter_full_canvas(&workbench);
    assert!(workbench.replace_asset_model(EditorAssetModel::new(
        "assets",
        vec![EditorAsset::new(
            "asset:mesh",
            "mesh.glb",
            EditorAssetKind::Model,
            "assets"
        ),]
    )));
    workbench.layout();
    let project =
        EditorWorkbench::dock_content_rect(workbench.dock_layout.panel_rect("project").unwrap());
    let tile = workbench.read_state(|s| EditorWorkbench::project_asset_tiles(project, s)[0].1);
    let scene = content(&workbench);
    let start = Point::new(tile.x + 12., tile.y + 12.);
    let drop = Point::new(scene.x + scene.width * 0.7, scene.y + 4.);
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(1200, 800, Theme::dark()));
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::pointer_move(drop));
    let outcome = runtime.dispatch_event(&UiEvent::pointer_up(drop));
    let action = outcome
        .application_actions
        .iter()
        .find(|a| a.name == crate::EDITOR_ASSET_DROP_ACTION)
        .expect("真实资源拖放请求");
    let request: EditorAssetDropRequest =
        serde_json::from_str(action.payload.as_deref().unwrap()).unwrap();
    assert_eq!(request.asset_id, "asset:mesh");
    near(request.scene_position[0], 0.7);
    near(request.scene_position[1], 4. / scene.height);
}
