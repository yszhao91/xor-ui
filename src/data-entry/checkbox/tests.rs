//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;

#[test]
fn checkbox_clicking_label_toggles_from_world_coordinates() {
    let mut checkbox = Checkbox::new(CheckboxConfig::new().label("Accept"));
    checkbox.transform_mut().set_position(40.0, 20.0);
    checkbox.update_transform(&Transform2D::identity());

    assert_eq!(
        checkbox.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(92.0, 32.0))
        ),
        EventPropagation::Stop
    );
    assert!(checkbox.is_checked());
}

#[test]
fn disabled_checkbox_does_not_toggle() {
    let mut checkbox = Checkbox::new(
        CheckboxConfig::new()
            .label("Disabled")
            .checked(true)
            .disabled(true),
    );
    checkbox.update_transform(&Transform2D::identity());

    assert_eq!(
        checkbox.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 12.0))
        ),
        EventPropagation::Continue
    );
    assert!(checkbox.is_checked());
}

#[test]
fn indeterminate_checkbox_click_becomes_checked() {
    let mut checkbox = Checkbox::new(CheckboxConfig::new().label("All").indeterminate(true));
    checkbox.update_transform(&Transform2D::identity());

    assert!(checkbox.is_indeterminate());
    assert_eq!(
        checkbox.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert!(checkbox.is_checked());
    assert!(!checkbox.is_indeterminate());
}

#[test]
fn checkbox_group_toggles_option_and_reports_values() {
    let mut group = CheckboxGroup::new(vec![
        CheckboxOption::new("apple", "Apple").checked(true),
        CheckboxOption::new("pear", "Pear"),
        CheckboxOption::new("orange", "Orange").disabled(true),
    ])
    .direction(CheckboxGroupDirection::Vertical);
    group.update_transform(&Transform2D::identity());

    assert_eq!(group.get_checked_values(), vec!["apple".to_string()]);
    assert_eq!(
        group.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, ROW_HEIGHT + VERTICAL_GAP + 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        group.get_checked_values(),
        vec!["apple".to_string(), "pear".to_string()]
    );
}

#[test]
fn checkbox_group_check_all_ignores_disabled_options() {
    let mut group = CheckboxGroup::new(vec![
        CheckboxOption::new("apple", "Apple"),
        CheckboxOption::new("pear", "Pear").disabled(true),
    ]);
    group.check_all(true);

    assert_eq!(group.get_checked_values(), vec!["apple".to_string()]);
    assert!(group.all_checked());
    assert!(!group.is_indeterminate());
}

#[test]
fn checkbox_renders_inside_transformed_position() {
    let mut checkbox = Checkbox::new(CheckboxConfig::new().label("Render").checked(true));
    checkbox.transform_mut().set_position(30.0, 40.0);

    let mut ctx = UIRenderContext::new_headless(240, 160, Theme::light());
    Component::render(&mut checkbox, &mut ctx);

    let rect = ctx
        .shape_renderer
        .debug_fill_rects()
        .first()
        .expect("checkbox box rect")
        .rect;
    assert!((rect.x - 30.0).abs() <= 0.01);
    assert!((rect.y - 44.0).abs() <= 0.01);
    assert!((rect.width - CHECKBOX_SIZE).abs() <= 0.01);
    assert!((rect.height - CHECKBOX_SIZE).abs() <= 0.01);
}
