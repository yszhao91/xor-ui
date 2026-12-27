//! 原按钮行为合同；保留真实点击坐标、disabled、ghost与测量验证。
use super::*;
use crate::core::{
    component::{Component, EventPropagation},
    interaction::UiEvent,
    renderer::Point,
    transform::Transform2D,
};
use std::{cell::Cell, rc::Rc};

#[test]
fn first_press_survives_focus_once_and_leaving_cancels_the_press() {
    let clicks = Rc::new(Cell::new(0));
    let count = Rc::clone(&clicks);
    let button =
        Button::new(ButtonConfig::new("确认").on_click(move || count.set(count.get() + 1)))
            .size(120., 36.);
    let mut runtime = crate::UiRuntime::new(button);
    let point = Point::new(12., 12.);
    let mut ctx = crate::UIRenderContext::new_headless(200, 100, crate::Theme::light());
    runtime.render(&mut ctx);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_move(point))
            .redraw_requested
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(runtime.dispatch_event(&UiEvent::pointer_up(point)).consumed);
    assert_eq!(clicks.get(), 1);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_leave());
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(clicks.get(), 1);
}

#[test]
fn loading_uses_runtime_clock_and_never_holds_keyboard_focus() {
    use web_time::{Duration, Instant};
    let now = Instant::now();
    let mut runtime = crate::UiRuntime::new(Button::primary("加载").loading(true));
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Tab))
            .focused
            .is_none()
    );
    runtime.tick(now);
    let mut ctx = crate::UIRenderContext::new_headless(160, 60, crate::Theme::dark());
    runtime.render(&mut ctx);
    assert!(
        runtime
            .tick(now + Duration::from_millis(1250))
            .redraw_requested
    );
    let button = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Button>()
        .unwrap();
    assert!((button.loading_phase - 0.25).abs() < 1e-6);
    button.config.loading = false;
    runtime.tick(now + Duration::from_secs(2));
    runtime.render(&mut ctx);
    assert!(!runtime.tick(now + Duration::from_secs(3)).redraw_requested);
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(crate::KeyCode::Tab))
            .focused
            .is_some()
    );
}
#[test]
fn auto_sized_buttons_measure_text_width() {
    let short = Button::new(ButtonConfig::new("OK"));
    let long = Button::new(ButtonConfig::new("Long button label"));

    assert!(short.local_bounds().width > 0.0);
    assert!(long.local_bounds().width > short.local_bounds().width);
}

#[test]
fn explicit_size_controls_local_bounds() {
    let button = Button::new(ButtonConfig::new("Fixed")).size(120.0, 36.0);
    let bounds = button.local_bounds();

    assert_eq!(bounds.width, 120.0);
    assert_eq!(bounds.height, 36.0);
}

#[test]
fn ghost_builder_sets_config() {
    let button = Button::primary("Ghost").ghost(true);

    assert!(button.config.ghost);
}

#[test]
fn mouse_click_triggers_callback_from_world_coordinates() {
    let clicks = Rc::new(Cell::new(0));
    let click_counter = Rc::clone(&clicks);
    let mut button = Button::new(
        ButtonConfig::new("Click").on_click(move || click_counter.set(click_counter.get() + 1)),
    )
    .position(20.0, 30.0);
    button.update_transform(&Transform2D::translate(100.0, 200.0));

    let result = Component::handle_event(
        &mut button,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(130.0, 240.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    assert!(button.clicked);
    assert_eq!(clicks.get(), 1);
}

#[test]
fn disabled_button_ignores_mouse_click() {
    let clicks = Rc::new(Cell::new(0));
    let click_counter = Rc::clone(&clicks);
    let mut button = Button::new(
        ButtonConfig::new("Disabled")
            .disabled(true)
            .on_click(move || click_counter.set(click_counter.get() + 1)),
    );

    let result = Component::handle_event(
        &mut button,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(8.0, 8.0)),
    );

    assert_eq!(result, EventPropagation::Continue);
    assert_eq!(clicks.get(), 0);
}

#[test]
fn primary_button_type_accessor_uses_readable_theme_foreground_for_all_solid_states() {
    let theme = crate::editor_dark_theme();
    let mut button = Button::primary("Save");
    assert_eq!(
        button.config.get_color_variant(),
        (crate::ComponentColor::primary(), ButtonVariant::Solid)
    );
    for state in [
        ButtonState::Default,
        ButtonState::Hover,
        ButtonState::Active,
        ButtonState::Pressed,
    ] {
        button.state = state;
        let text =
            button
                .config
                .button_type
                .get_text_color(&theme, &button.state, button.config.disabled);
        let background =
            button
                .config
                .button_type
                .get_bg_color(&theme, &button.state, button.config.disabled);
        assert_eq!(text, theme.colors.text_on_primary);
        assert!(super::colors::contrast(text, background) >= 4.5);
    }
    button.config.disabled = true;
    assert_eq!(
        button
            .config
            .button_type
            .get_text_color(&theme, &button.state, true),
        theme.colors.text_disabled
    );
}

#[test]
fn other_solid_semantics_choose_their_own_foreground_for_actual_state_background() {
    use crate::core::color_type::{ComponentColor, PresetColor, SemanticColor};
    for mut theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        // Primary前景故意设为不适合其他色板的颜色；其他语义必须独立取色。
        theme.colors.text_on_primary = [1., 0., 1., 1.];
        let colors = [
            ComponentColor::Semantic(SemanticColor::Default),
            ComponentColor::success(),
            ComponentColor::warning(),
            ComponentColor::error(),
            ComponentColor::info(),
            ComponentColor::Preset(PresetColor::Gold),
            ComponentColor::Preset(PresetColor::Lime),
        ];
        for color in colors {
            for state in [
                ButtonState::Default,
                ButtonState::Hover,
                ButtonState::Pressed,
            ] {
                let text =
                    get_button_text_color(color, ButtonVariant::Solid, &state, false, &theme);
                let background =
                    get_button_bg_color(color, ButtonVariant::Solid, &state, false, &theme);
                assert!(super::colors::contrast(text, background) >= 4.5);
            }
        }
    }
}
