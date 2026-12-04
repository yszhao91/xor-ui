//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::core::Theme;

#[test]
fn editor_workbench_renders_toolbar_variant_for_narrow_width() {
    let mut workbench = reference_toolbar_workbench(420.0, 640.0);
    workbench.transform_mut().set_position(0.0, 0.0);
    workbench.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(420, 640, Theme::light());
    workbench.render(&mut ctx);

    let toolbar_buttons = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| {
            let rect = entry.rect;
            rect.y >= MENU_BAR_HEIGHT
                && rect.y <= MENU_BAR_HEIGHT + TOOLBAR_HEIGHT
                && (rect.width - 28.0).abs() <= 0.01
        })
        .count();

    assert_eq!(toolbar_buttons, 7);

    workbench.set_runtime_state(EditorRuntimeState::Playing);
    let mut playing_ctx = UIRenderContext::new_headless(420, 640, Theme::light());
    workbench.render(&mut playing_ctx);
    let playing_buttons = playing_ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| {
            let rect = entry.rect;
            rect.y >= MENU_BAR_HEIGHT
                && rect.y <= MENU_BAR_HEIGHT + TOOLBAR_HEIGHT
                && (rect.width - 28.0).abs() <= 0.01
        })
        .count();
    assert_eq!(playing_buttons, workbench.profile.toolbar_compact.len());
}

#[test]
fn editor_workbench_renders_custom_panel_content_surfaces() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.transform_mut().set_position(0.0, 0.0);
    workbench.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(980, 640, Theme::light());
    workbench.render(&mut ctx);

    let project_rect = workbench
        .dock_layout
        .panel_rect("project")
        .expect("project panel rect should exist after render");

    let content = EditorWorkbench::dock_content_rect(project_rect);
    let state = workbench.state_snapshot();
    let tile_rects = EditorWorkbench::project_asset_tiles(content, &state);
    let fills = ctx.shape_renderer.debug_fill_rects();

    for (asset, expected) in tile_rects {
        assert!(
            fills.iter().any(|entry| {
                (entry.rect.x - expected.x).abs() <= 0.01
                    && (entry.rect.y - expected.y).abs() <= 0.01
                    && (entry.rect.width - expected.width).abs() <= 0.01
                    && (entry.rect.height - expected.height).abs() <= 0.01
            }),
            "expected AssetItemView to render tile surface for {} at {:?}",
            asset.id,
            expected
        );
    }
}

#[test]
fn editor_workbench_project_tiles_stay_inside_project_panel() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    let project_rect = workbench
        .dock_layout
        .panel_rect("project")
        .expect("project panel rect");
    let content = EditorWorkbench::dock_content_rect(project_rect);
    let state = workbench.state_snapshot();

    for (asset, tile) in EditorWorkbench::project_asset_tiles(content, &state) {
        assert_rect_within(&asset.id, content, tile);
    }
}

#[test]
fn editor_chip_uses_checkable_tag_interaction() {
    let mut chip = panels::editor_chip("Gizmos", Rect::new(10.0, 12.0, 72.0, 22.0), false);

    assert!(!chip.is_checked());
    assert_eq!(
        Component::handle_event(
            &mut chip,
            &mut xor_ui::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(24.0, 22.0))
        ),
        EventPropagation::Stop
    );
    assert!(chip.is_checked());
}

#[test]
fn editor_css_like_style_props_render_surface_text_and_spacing() {
    let colors = theme::editor_colors(&editor_theme());
    let style = StyleProps::new()
        .size(96.0, 28.0)
        .margin_vh(3.0, 5.0)
        .padding_vh(2.0, 6.0)
        .background([0.12, 0.16, 0.22, 1.0])
        .border_color(colors.accent)
        .border_width(1.0)
        .border_radius(4.0)
        .color(colors.text)
        .font_size(12.0);

    let mut surface = StyledSurface::from_rect(Rect::new(24.0, 36.0, 96.0, 28.0)).style(style);
    surface.update_transform(&Transform2D::identity());
    let mut text = StyledText::new("FPS")
        .position(24.0, 36.0)
        .style(style)
        .baseline(TextBaseline::Top);
    text.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(180, 120, Theme::light());
    Component::render(&mut surface, &mut ctx);
    Component::render(&mut text, &mut ctx);

    assert_eq!(style.margin.unwrap().horizontal(), 10.0);
    assert!(ctx.shape_renderer.debug_fill_rects().iter().any(|entry| {
        (entry.rect.x - 24.0).abs() <= 0.01
            && (entry.rect.y - 36.0).abs() <= 0.01
            && (entry.rect.width - 96.0).abs() <= 0.01
            && (entry.rect.height - 28.0).abs() <= 0.01
    }));
}
