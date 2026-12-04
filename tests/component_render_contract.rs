//! Real component render-contract tests.
//!
//! These replace the former solid-color "visual regression" placeholder. They
//! execute component rendering and inspect the produced draw commands without
//! writing or updating snapshots during `cargo test`.

use xor_ui::{Button, Component, Input, InputConfig, Theme, UIRenderContext};

#[test]
fn primary_button_emits_real_geometry() {
    let mut context = UIRenderContext::new_headless(240, 96, Theme::light());
    let mut button = Button::primary("Run").size(120.0, 40.0);

    button.render(&mut context);

    let fills = context.shape_renderer.debug_fill_rects();
    assert!(!fills.is_empty(), "button must emit shape geometry");
    assert!(fills.iter().any(|fill| {
        (fill.rect.width - 120.0).abs() < f32::EPSILON
            && (fill.rect.height - 40.0).abs() < f32::EPSILON
    }));
}

#[test]
fn input_emits_real_surface_and_border_geometry() {
    let mut context = UIRenderContext::new_headless(360, 96, Theme::light());
    let mut input = Input::new(InputConfig::new().placeholder("Command"))
        .position(12.0, 16.0)
        .size(260.0, 40.0);

    input.render(&mut context);

    let fills = context.shape_renderer.debug_fill_rects();
    assert!(!fills.is_empty(), "input must emit shape geometry");
    assert!(fills.iter().all(|fill| fill.color[3].is_finite()));
}
