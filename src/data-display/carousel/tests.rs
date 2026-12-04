//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

fn sample_carousel() -> Carousel {
    Carousel::new(CarouselConfig::new()).slides([
        CarouselSlide::new("Scene").description("Editor viewport"),
        CarouselSlide::new("Inspector").description("Entity details"),
        CarouselSlide::new("Assets").description("Project browser"),
    ])
}

#[test]
fn carousel_renders_slide_surface_nav_and_dots() {
    let mut carousel = sample_carousel();
    let mut ctx = UIRenderContext::new_headless(480, 240, Theme::light());

    carousel.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 6,
        "carousel should render container, slide, nav buttons and dots: {fills:?}"
    );
    assert_eq!(carousel.local_bounds().width, DEFAULT_WIDTH);
    assert_eq!(carousel.current_index(), 0);
}

#[test]
fn carousel_next_and_previous_wrap_active_index() {
    let mut carousel = sample_carousel();

    carousel.previous();
    assert_eq!(carousel.current_index(), 2);
    assert_eq!(carousel.last_action, CarouselAction::Previous);

    carousel.next();
    assert_eq!(carousel.current_index(), 0);
    assert_eq!(carousel.last_action, CarouselAction::Next);
}

#[test]
fn carousel_nav_click_changes_slide() {
    let mut carousel = sample_carousel();
    let next = carousel.next_rect();
    let point = Point::new(next.x + next.width / 2.0, next.y + next.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut carousel,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(carousel.current_index(), 1);
    assert_eq!(carousel.last_action, CarouselAction::Next);
}

#[test]
fn carousel_dot_click_selects_slide() {
    let mut carousel = sample_carousel();
    let dot = carousel.dot_rect(2);
    let point = Point::new(dot.x + dot.width / 2.0, dot.y + dot.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut carousel,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(carousel.current_index(), 2);
    assert_eq!(carousel.last_action, CarouselAction::Select(2));
}

#[test]
fn carousel_hover_tracks_dot_and_nav() {
    let mut carousel = sample_carousel();
    let dot = carousel.dot_rect(1);
    let point = Point::new(dot.x + dot.width / 2.0, dot.y + dot.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut carousel,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(carousel.hovered_dot(), Some(1));
}

#[test]
fn empty_carousel_renders_empty_surface() {
    let mut carousel = Carousel::default();
    let mut ctx = UIRenderContext::new_headless(480, 240, Theme::light());

    carousel.render(&mut ctx);

    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
    assert_eq!(carousel.current_index(), 0);
}
