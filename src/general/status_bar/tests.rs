//! 原公开状态栏合同，保持表面、样式与指针行为。
use super::*;
use crate::core::component::Component;
use crate::core::renderer::GlyphInfo;
use crate::core::transform::Transform2D;
use crate::core::{EventPropagation, Point, StyleProps, Theme, UIRenderContext, UiEvent};

fn status_bar(width: f32) -> StatusBar {
    StatusBar::new(vec![
        StatusBarItem::text("ready", "Ready")
            .tone(StatusBarItemTone::Success)
            .clickable(true),
        StatusBarItem::metric("scene", "Scene", "Sample").min_visible_width(420.0),
        StatusBarItem::metric("fps", "FPS", "60")
            .placement(StatusBarItemPlacement::Right)
            .tone(StatusBarItemTone::Accent),
    ])
    .position(20.0, 30.0)
    .size(width, 28.0)
}

#[test]
fn status_bar_hides_items_below_min_visible_width_and_renders_surface() {
    let mut bar = status_bar(360.0);
    let mut ctx = UIRenderContext::new_headless(480, 120, Theme::light());

    assert!(
        !bar.item_rects()
            .iter()
            .any(|(index, _)| bar.items[*index].key == "scene")
    );

    Component::render(&mut bar, &mut ctx);
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.color == [0.08, 0.09, 0.11, 1.0]
                && (entry.rect.width - 360.0).abs() <= 0.01)
    );
}

#[test]
fn status_bar_clicks_interactive_items_from_world_coordinates() {
    let mut bar = status_bar(480.0);
    bar.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut bar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(140.0, 244.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(bar.take_clicked_key().as_deref(), Some("ready"));

    assert_eq!(
        Component::handle_event(
            &mut bar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(250.0, 244.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(bar.clicked_key(), None);
}

#[test]
fn status_bar_uses_style_props_for_surface_states_and_tone_text() {
    let background = [0.12, 0.13, 0.18, 1.0];
    let border = [0.31, 0.35, 0.42, 1.0];
    let separator = [0.48, 0.53, 0.61, 1.0];
    let hover = [0.20, 0.25, 0.33, 1.0];
    let success = [0.30, 0.88, 0.46, 1.0];
    let mut bar = StatusBar::new(vec![
        StatusBarItem::text("ready", "Ready")
            .tone(StatusBarItemTone::Success)
            .clickable(true),
        StatusBarItem::text("mode", "Edit"),
    ])
    .size(260.0, 30.0)
    .style(
        StyleProps::new()
            .background(background)
            .padding_x(16.0)
            .height(30.0),
    )
    .border_style(StyleProps::new().background(border).height(2.0))
    .separator_style(StyleProps::new().background(separator).height(14.0))
    .hover_style(StyleProps::new().background(hover).border_radius(5.0))
    .success_text_style(StyleProps::new().color(success).font_size(13.0));
    bar.hovered_key = Some("ready".to_string());

    let mut ctx = UIRenderContext::new_headless(320, 80, Theme::light());
    for ch in "ReadyEdit".chars() {
        ctx.text_renderer.insert_test_glyph(
            ch,
            GlyphInfo {
                uv: [0.0, 0.0, 0.1, 0.1],
                offset_x: 0.0,
                offset_y: 0.0,
                width: 6.0,
                height: 12.0,
                is_color: false,
            },
        );
    }

    Component::render(&mut bar, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills
            .iter()
            .any(|entry| entry.color == background && (entry.rect.height - 30.0).abs() <= 0.01)
    );
    assert!(
        fills
            .iter()
            .any(|entry| entry.color == border && (entry.rect.height - 2.0).abs() <= 0.01)
    );
    assert!(
        fills
            .iter()
            .any(|entry| entry.color == separator && (entry.rect.height - 14.0).abs() <= 0.01)
    );
    assert!(fills.iter().any(|entry| entry.color == hover));
    assert!(
        ctx.text_renderer
            .data
            .vertices
            .iter()
            .any(|vertex| vertex.color == success)
    );
}
