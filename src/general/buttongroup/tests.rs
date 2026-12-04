//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::component::Component;
use crate::core::theme::Theme;

#[test]
fn button_group_measures_buttons_from_content() {
    let short = ButtonGroup::from_buttons(vec![
        ButtonConfig::new("A"),
        ButtonConfig::new("Long label"),
    ]);
    let long = ButtonGroup::from_buttons(vec![
        ButtonConfig::new("A"),
        ButtonConfig::new("Longer label for layout"),
    ]);

    assert!(short.local_bounds().width > 0.0);
    assert!(long.local_bounds().width > short.local_bounds().width);
}

#[test]
fn button_group_radio_click_updates_selected_index() {
    let mut group = ButtonGroup::new(
        ButtonGroupConfig::new(vec![
            ButtonConfig::new("Left"),
            ButtonConfig::new("Middle"),
            ButtonConfig::new("Right"),
        ])
        .mode(ButtonGroupMode::Radio)
        .gap(8.0),
    )
    .position(20.0, 30.0);
    group.update_transform(&Transform2D::translate(100.0, 200.0));

    let first_width = Button::new(ButtonConfig::new("Left")).local_bounds().width;
    let result = Component::handle_event(
        &mut group,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(120.0 + first_width + 12.0, 246.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    assert_eq!(group.get_selected_index(), Some(1));
    assert_eq!(group.clicked_index(), Some(1));
    assert_eq!(group.take_clicked_index(), Some(1));
    assert_eq!(group.clicked_index(), None);
}

#[test]
fn button_group_ignores_disabled_buttons() {
    let mut group = ButtonGroup::new(
        ButtonGroupConfig::new(vec![
            ButtonConfig::new("Left"),
            ButtonConfig::new("Middle").disabled(true),
        ])
        .mode(ButtonGroupMode::Radio)
        .gap(8.0),
    );

    let first_width = Button::new(ButtonConfig::new("Left")).local_bounds().width;
    let result = Component::handle_event(
        &mut group,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(first_width + 18.0, 12.0)),
    );

    assert_eq!(result, EventPropagation::Continue);
    assert_eq!(group.get_selected_index(), None);
}

#[test]
fn button_group_renders_child_buttons() {
    let mut group =
        ButtonGroup::from_buttons(vec![ButtonConfig::new("Left"), ButtonConfig::new("Right")])
            .gap(8.0);
    let mut ctx = UIRenderContext::new_headless(300, 80, Theme::light());

    Component::render(&mut group, &mut ctx);

    assert!(
        ctx.shape_renderer.debug_fill_rects().len() >= 2,
        "button group should render each child button"
    );
}
