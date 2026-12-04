//! 原颜色契约测试保持，后续补自由颜色与原生编辑验收。

use super::*;
use crate::core::Theme;
use crate::core::component::Component;

fn picker() -> ColorPicker {
    ColorPicker::color([0.08627451, 0.46666667, 1.0, 1.0])
}

#[test]
fn color_picker_renders_control_background_and_swatch() {
    let mut picker = picker();
    let mut ctx = UIRenderContext::new_headless(260, 80, Theme::light());

    Component::render(&mut picker, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= DEFAULT_WIDTH));
    assert!(
        fills
            .iter()
            .any(|fill| fill.color == [0.08627451, 0.46666667, 1.0, 1.0])
    );
}

#[test]
fn opening_picker_renders_layered_popup_and_presets() {
    let mut picker = picker().open(true);
    let mut ctx = UIRenderContext::new_headless(640, 700, Theme::light());

    Component::render(&mut picker, &mut ctx);

    assert!(ctx.has_render_layer(crate::core::RenderLayer::MODAL));
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.width >= POPUP_WIDTH)
    );
}

#[test]
fn clicking_control_toggles_popup() {
    let mut picker = picker();

    assert_eq!(
        Component::handle_event(
            &mut picker,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 8.0))
        ),
        EventPropagation::Stop
    );
    assert!(picker.is_open);

    Component::handle_event(
        &mut picker,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(8.0, 8.0)),
    );
    assert!(!picker.is_open);
}

#[test]
fn clicking_swatch_updates_color() {
    let mut picker = picker().open(true);
    let swatch = picker.swatch_rect(2);

    assert_eq!(
        Component::handle_event(
            &mut picker,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(swatch.x + 3.0, swatch.y + 3.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(picker.selected_swatch(), Some(2));
    assert_eq!(picker.take_changed_color(), Some(DEFAULT_PRESETS[2]));
}

#[test]
fn outside_click_closes_popup() {
    let mut runtime = crate::core::UiRuntime::new(picker());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(8.0, 8.0)));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(400.0, 400.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn disabled_picker_ignores_events() {
    let mut picker = picker().disabled(true);

    assert_eq!(
        Component::handle_event(
            &mut picker,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 8.0))
        ),
        EventPropagation::Continue
    );
    assert!(!picker.is_open);
    assert_eq!(picker.changed_color(), None);
}

#[test]
fn keyboard_navigation_selects_preset_and_escape_closes() {
    let mut runtime = crate::core::UiRuntime::new(picker());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<ColorPicker>()
            .unwrap()
            .hovered_swatch(),
        Some(5)
    );

    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<ColorPicker>()
            .unwrap()
            .take_changed_color(),
        Some(DEFAULT_PRESETS[5])
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn tab_moves_within_color_controls_until_explicit_escape() {
    let mut runtime = crate::core::UiRuntime::new(picker());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(8.0, 8.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(!runtime.overlays().is_empty());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn custom_presets_and_empty_state_render() {
    let mut picker = ColorPicker::default().presets([]);
    let mut ctx = UIRenderContext::new_headless(260, 160, Theme::light());
    picker.is_open = true;

    Component::render(&mut picker, &mut ctx);

    assert!(picker.selected_swatch().is_none());
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.height >= 36.0)
    );
}

mod contracts;
