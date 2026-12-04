//! 场景面板。

use xor_ui::core::component::Component;
use xor_ui::core::{Point, Rect, UIRenderContext};
use xor_ui::{Canvas, CanvasConfig, CanvasRenderProfile};

use super::super::layout;
use super::super::model::EditorEntity;
use super::super::model::SceneViewMode;
use super::super::state::EditorWorkbenchState;
use super::{
    SharedSceneCanvas, draw_label, draw_panel_outline, editor_chip, editor_colors, selected_entity,
};

mod chrome;
mod document_toolbar;
pub(in crate::editor::workbench) use document_toolbar::{
    HEIGHT as DOCUMENT_TOOLBAR_HEIGHT, document_toolbar_rect, document_toolbar_visible,
};
#[cfg(test)]
mod view_controls_tests;
#[cfg(test)]
mod viewport_layout_tests;

const SCENE_CHROME_HEIGHT: f32 = 28.0;
const SCENE_CONTROLS_WIDTH: f32 = 112.0;
const SKETCH_GRID_STEP: f32 = 24.0;

/// 同一模式能力统一决定控件条、真实Canvas、Chrome、参考框与指针区域。
pub(in crate::editor::workbench) fn scene_viewport_rect(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Rect {
    let viewport = layout::scene_viewport_rect(rect, scene_view_controls_visible(state));
    if let Some(tools) = document_toolbar_rect(rect, state) {
        Rect::new(
            viewport.x,
            tools.bottom(),
            viewport.width,
            (viewport.bottom() - tools.bottom()).max(0.0),
        )
    } else {
        viewport
    }
}

fn scene_view_controls_visible(state: &EditorWorkbenchState) -> bool {
    !state
        .scene_edit_mode_registry
        .get(state.scene_edit_modes.active())
        .is_some_and(|mode| {
            mode.has_capability(super::super::model::SceneEditCapability::HIDE_VIEW_MODE_CONTROLS)
        })
}

pub(in crate::editor::workbench) fn viewport_chrome_command_at(
    rect: Rect,
    state: &EditorWorkbenchState,
    point: Point,
) -> Option<String> {
    chrome::command_at(
        scene_viewport_rect(rect, state),
        &state.viewport_chrome,
        point,
    )
}

pub(in crate::editor::workbench) fn scene_view_controls(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> impl Iterator<Item = (SceneViewMode, Rect)> {
    // 同一几何Owner供绘制和命中消费，隐藏后不能遗留透明点击热区。
    let visible = scene_view_controls_visible(state);
    let x = rect.right() - SCENE_CONTROLS_WIDTH + 4.0;
    [
        (SceneViewMode::TwoD, Rect::new(x, rect.y + 3.0, 48.0, 22.0)),
        (
            SceneViewMode::ThreeD,
            Rect::new(x + 52.0, rect.y + 3.0, 52.0, 22.0),
        ),
    ]
    .into_iter()
    .take(if visible { 2 } else { 0 })
}

pub(in crate::editor::workbench) fn new_scene_canvas(profile: CanvasRenderProfile) -> Canvas {
    Canvas::new(
        CanvasConfig::new(1.0, 1.0)
            .with_id("editor.scene")
            .with_profile(profile)
            .with_background([0.055, 0.062, 0.075, 1.0])
            .with_grid(false)
            .with_overlay_label(false)
            .redraw_on_hover(false)
            .with_border_radius(3.0),
    )
}

pub(in crate::editor::workbench) fn configure_scene_canvas(canvas: &mut Canvas, viewport: Rect) {
    canvas.set_size(viewport.width, viewport.height);
    canvas.transform_mut().set_position(viewport.x, viewport.y);
}

pub(in crate::editor::workbench) fn scene_entity_frames(
    rect: Rect,
    entities: &[EditorEntity],
    state: &EditorWorkbenchState,
) -> Vec<(EditorEntity, Rect)> {
    layout::scene_entity_frames(scene_viewport_rect(rect, state), entities)
}

pub(super) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &EditorWorkbenchState,
    scene_canvas: &SharedSceneCanvas,
) {
    let colors = editor_colors(&ctx.theme);
    if scene_view_controls_visible(state) {
        let document_bar = Rect::new(rect.x, rect.y, rect.width, SCENE_CHROME_HEIGHT);
        super::draw_panel_block(ctx, document_bar, 3.0, colors.muted_surface);
    }
    for (mode, chip) in scene_view_controls(rect, state) {
        let text = if mode == SceneViewMode::TwoD {
            state.profile.scene.two_d_label
        } else {
            state.profile.scene.three_d_label
        };
        let mut chip = editor_chip(text, chip, state.scene_view_mode == mode);
        Component::render(&mut chip, ctx);
    }

    let viewport = scene_viewport_rect(rect, state);
    let mut scene_canvas = scene_canvas
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    configure_scene_canvas(&mut scene_canvas, viewport);
    scene_canvas.render(ctx);

    // 内置屏幕网格属于参考场景；真实宿主负责提供与自身相机一致的坐标反馈。
    if state.scene_view_mode == SceneViewMode::TwoD && state.profile.scene.show_reference_overlay {
        draw_sketch_grid(ctx, viewport);
    } else if state.profile.scene.show_three_d_horizon {
        let horizon = viewport.y + viewport.height * 0.58;
        ctx.draw_line(
            Point::new(viewport.x + 12.0, horizon),
            Point::new(viewport.right() - 12.0, horizon),
            1.0,
            [1.0, 1.0, 1.0, 0.12],
        );
    }

    let selected_entity = selected_entity(state);
    if state.profile.scene.show_reference_overlay {
        let selected = scene_entity_frames(rect, &state.entities, state)
            .into_iter()
            .find(|(entity, _)| entity.id == selected_entity.id)
            .map(|(_, frame)| frame)
            .unwrap_or_else(|| Rect::new(viewport.x + 16.0, viewport.y + 16.0, 42.0, 32.0));
        draw_panel_outline(ctx, selected, 6.0, 2.0, colors.accent);
        draw_label(
            ctx,
            &selected_entity.scene_note,
            selected.x + 10.0,
            selected.y + 16.0,
            11.0,
            [1.0, 1.0, 1.0, 0.92],
        );
    }
    chrome::render(ctx, viewport, state);
}

/// 绘制草图工作台的屏幕空间参考网格；低透明度保证几何与选择高亮优先。
fn draw_sketch_grid(ctx: &mut UIRenderContext, viewport: Rect) {
    let center_x = viewport.x + viewport.width * 0.5;
    let center_y = viewport.y + viewport.height * 0.5;
    let columns = (viewport.width / SKETCH_GRID_STEP).ceil() as i32 + 1;
    let rows = (viewport.height / SKETCH_GRID_STEP).ceil() as i32 + 1;
    for index in -columns..=columns {
        let x = center_x + index as f32 * SKETCH_GRID_STEP;
        if x >= viewport.x && x <= viewport.right() {
            let major = index % 5 == 0;
            ctx.draw_line(
                Point::new(x, viewport.y),
                Point::new(x, viewport.bottom()),
                1.0,
                if major {
                    [0.62, 0.67, 0.74, 0.14]
                } else {
                    [0.62, 0.67, 0.74, 0.06]
                },
            );
        }
    }
    for index in -rows..=rows {
        let y = center_y + index as f32 * SKETCH_GRID_STEP;
        if y >= viewport.y && y <= viewport.bottom() {
            let major = index % 5 == 0;
            ctx.draw_line(
                Point::new(viewport.x, y),
                Point::new(viewport.right(), y),
                1.0,
                if major {
                    [0.62, 0.67, 0.74, 0.14]
                } else {
                    [0.62, 0.67, 0.74, 0.06]
                },
            );
        }
    }
    ctx.draw_line(
        Point::new(center_x, viewport.y),
        Point::new(center_x, viewport.bottom()),
        1.0,
        [0.30, 0.78, 0.46, 0.52],
    );
    ctx.draw_line(
        Point::new(viewport.x, center_y),
        Point::new(viewport.right(), center_y),
        1.0,
        [0.96, 0.38, 0.32, 0.52],
    );
    draw_label(
        ctx,
        "Y",
        center_x + 8.0,
        viewport.y + 16.0,
        11.0,
        [0.30, 0.90, 0.52, 0.9],
    );
    draw_label(
        ctx,
        "X",
        viewport.right() - 18.0,
        center_y - 9.0,
        11.0,
        [1.0, 0.48, 0.40, 0.9],
    );
}
