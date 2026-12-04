//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;

#[test]
fn radio_clicking_label_checks_from_world_coordinates() {
    let mut radio = Radio::new(RadioConfig::new().label("Apple"));
    radio.transform_mut().set_position(40.0, 20.0);
    radio.update_transform(&Transform2D::identity());

    assert_eq!(
        radio.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(92.0, 32.0))
        ),
        EventPropagation::Stop
    );
    assert!(radio.is_checked());
}

#[test]
fn disabled_radio_does_not_toggle() {
    let mut radio = Radio::new(RadioConfig::new().label("Disabled").disabled(true));
    radio.update_transform(&Transform2D::identity());

    assert_eq!(
        radio.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 12.0))
        ),
        EventPropagation::Continue
    );
    assert!(!radio.is_checked());
}

#[test]
fn radio_group_toggles_option_and_reports_value() {
    let mut group = RadioGroup::new(vec![
        RadioOption::new("apple", "Apple"),
        RadioOption::new("pear", "Pear"),
        RadioOption::new("orange", "Orange"),
    ])
    .direction(RadioGroupDirection::Vertical)
    .value("apple");
    group.update_transform(&Transform2D::identity());

    assert_eq!(
        group.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, ROW_HEIGHT + VERTICAL_GAP + 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(group.get_value(), "pear");
    assert_eq!(group.selected_value(), Some("pear"));
}

#[test]
fn radio_group_ignores_disabled_options() {
    let mut group = RadioGroup::new(vec![
        RadioOption::new("apple", "Apple"),
        RadioOption::new("pear", "Pear").disabled(true),
    ])
    .direction(RadioGroupDirection::Vertical)
    .value("apple");
    group.update_transform(&Transform2D::identity());

    assert_eq!(
        group.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, ROW_HEIGHT + VERTICAL_GAP + 12.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(group.get_value(), "apple");
}

#[test]
fn radio_group_uses_world_coordinates() {
    let mut group = RadioGroup::new(vec![RadioOption::new("a", "A"), RadioOption::new("b", "B")])
        .direction(RadioGroupDirection::Horizontal)
        .position(20.0, 30.0);
    group.update_transform(&Transform2D::translate(100.0, 200.0));
    let first_width = Radio::measure_size("A").0;

    assert_eq!(
        group.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(
                120.0 + first_width + HORIZONTAL_GAP + 8.0,
                242.0
            ))
        ),
        EventPropagation::Stop
    );
    assert_eq!(group.get_value(), "b");
}

#[test]
fn radio_button_clicks_from_world_coordinates() {
    let mut button = RadioButton::new(RadioConfig::new().label("Option"))
        .position(24.0, 18.0)
        .button_style(RadioButtonStyle::Outline);
    button.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        button.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(140.0, 232.0))
        ),
        EventPropagation::Stop
    );
    assert!(button.is_checked());
}

#[test]
fn radio_group_button_option_type_selects_value() {
    let mut group = RadioGroup::new(vec![
        RadioOption::new("day", "Day"),
        RadioOption::new("week", "Week"),
        RadioOption::new("month", "Month"),
    ])
    .option_type(RadioGroupOptionType::Button)
    .button_style(RadioButtonStyle::Solid);
    group.update_transform(&Transform2D::identity());
    let first_width = RadioButton::measure_size("Day").0;

    assert_eq!(
        group.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(first_width + 10.0, 16.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(group.get_value(), "week");
}

#[test]
fn radio_renders_transform_aware_shapes() {
    let mut radio =
        Radio::new(RadioConfig::new().label("Render").checked(true)).position(40.0, 30.0);
    let mut ctx = UIRenderContext::new_headless(200, 100, Theme::light());

    Component::render(&mut radio, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills
            .iter()
            .any(|entry| entry.rect.x >= 40.0 && entry.rect.y >= 30.0),
        "radio should render through transform-aware context calls"
    );
}
