//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn steps() -> Steps {
    Steps::with_steps(
        StepsConfig::new().current(1),
        [
            Step::new("Create").description("Create scene"),
            Step::new("Configure").description("Set systems"),
            Step::new("Play").description("Run preview"),
            Step::new("Publish").disabled(true),
        ],
    )
}

#[test]
fn horizontal_steps_render_surface_icons_and_connectors() {
    let mut steps = steps();
    let mut ctx = UIRenderContext::new_headless(700, 140, Theme::light());

    Component::render(&mut steps, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills
            .iter()
            .any(|fill| fill.rect.width >= DEFAULT_HORIZONTAL_WIDTH)
    );
    assert!(
        fills
            .iter()
            .filter(|fill| {
                (fill.rect.width - ICON_SIZE).abs() <= 0.01
                    && (fill.rect.height - ICON_SIZE).abs() <= 0.01
            })
            .count()
            >= 4
    );
    assert!(fills.iter().any(|fill| fill.rect.height <= 2.0));
}

#[test]
fn clicking_step_updates_current_from_world_coordinates() {
    let mut steps = steps().position(20.0, 30.0);
    steps.update_transform(&Transform2D::translate(100.0, 200.0));
    let step_two = steps.step_layouts()[2].hit;

    assert_eq!(
        Component::handle_event(
            &mut steps,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(
                120.0 + step_two.x + 4.0,
                230.0 + step_two.y + 4.0
            ))
        ),
        EventPropagation::Stop
    );
    assert_eq!(steps.current_index(), 2);
    assert_eq!(steps.take_clicked_index(), Some(2));
}

#[test]
fn disabled_step_does_not_activate() {
    let mut steps = steps();
    let disabled = steps.step_layouts()[3].hit;

    assert_eq!(
        Component::handle_event(
            &mut steps,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(disabled.x + 4.0, disabled.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(steps.current_index(), 1);
    assert_eq!(steps.clicked_index(), None);
}

#[test]
fn keyboard_navigation_moves_current_step() {
    let mut steps = steps();

    assert_eq!(
        Component::handle_event(
            &mut steps,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Right)
        ),
        EventPropagation::Stop
    );
    assert_eq!(steps.current_index(), 2);

    assert_eq!(
        Component::handle_event(
            &mut steps,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Left)
        ),
        EventPropagation::Stop
    );
    assert_eq!(steps.current_index(), 1);
}

#[test]
fn vertical_steps_compute_taller_bounds_and_render() {
    let mut steps = steps().direction(StepsDirection::Vertical);
    let mut ctx = UIRenderContext::new_headless(380, 360, Theme::light());

    Component::render(&mut steps, &mut ctx);

    assert!(steps.local_bounds().height >= STEP_VERTICAL_HEIGHT * 4.0);
    assert!(ctx.shape_renderer.debug_fill_rects().len() >= 8);
}

#[test]
fn error_status_uses_error_state() {
    let mut steps = Steps::with_steps(
        StepsConfig::new().current(1).status(StepsStatus::Error),
        [Step::new("One"), Step::new("Two"), Step::new("Three")],
    );
    let mut ctx = UIRenderContext::new_headless(680, 120, Theme::light());

    Component::render(&mut steps, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.color == [1.0, 0.95, 0.95, 1.0])
    );
}

#[test]
fn empty_steps_render_empty_state() {
    let mut steps = Steps::default();
    let mut ctx = UIRenderContext::new_headless(680, 120, Theme::light());

    Component::render(&mut steps, &mut ctx);

    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
}
