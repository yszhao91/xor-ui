//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn pagination() -> Pagination {
    Pagination::new(
        PaginationConfig::new(95)
            .current(5)
            .page_size(10)
            .show_total(true)
            .show_size_changer(true),
    )
}

#[test]
fn pagination_renders_buttons_backgrounds_and_current_page() {
    let mut pagination = pagination();
    let mut ctx = UIRenderContext::new_headless(640, 80, Theme::light());

    Component::render(&mut pagination, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills
            .iter()
            .filter(|fill| fill.rect.height == BUTTON_SIZE)
            .count()
            >= 8
    );
    assert!(
        fills
            .iter()
            .any(|fill| fill.color == Theme::light().colors.primary)
    );
}

#[test]
fn clicking_next_and_prev_changes_pages_from_world_coordinates() {
    let mut pagination = pagination().position(20.0, 30.0);
    pagination.update_transform(&Transform2D::translate(100.0, 200.0));
    let next = pagination
        .target_rects()
        .into_iter()
        .find(|(target, _)| *target == PaginationTarget::Next)
        .expect("next rect")
        .1;

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + next.x + 4.0, 230.0 + next.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 6);
    assert_eq!(pagination.take_clicked_page(), Some(6));

    let prev = pagination
        .target_rects()
        .into_iter()
        .find(|(target, _)| *target == PaginationTarget::Prev)
        .expect("prev rect")
        .1;
    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + prev.x + 4.0, 230.0 + prev.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 5);
}

#[test]
fn disabled_prev_at_first_page_does_not_change() {
    let mut pagination = Pagination::total(20).current(1);
    let prev = pagination
        .target_rects()
        .into_iter()
        .find(|(target, _)| *target == PaginationTarget::Prev)
        .expect("prev rect")
        .1;

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(prev.x + 4.0, prev.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 1);
    assert_eq!(pagination.clicked_page(), None);
}

#[test]
fn clicking_page_number_reports_page() {
    let mut pagination = pagination();
    let page_6 = pagination
        .target_rects()
        .into_iter()
        .find(|(target, _)| *target == PaginationTarget::Page(6))
        .expect("page rect")
        .1;

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(page_6.x + 4.0, page_6.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 6);
    assert_eq!(pagination.take_clicked_page(), Some(6));
}

#[test]
fn size_changer_updates_page_size() {
    let mut pagination = pagination().page_size_options([10, 20, 50]);
    let size_20 = pagination
        .target_rects()
        .into_iter()
        .find(|(target, _)| *target == PaginationTarget::PageSize(20))
        .expect("page size rect")
        .1;

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(size_20.x + 4.0, size_20.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.page_size_value(), 20);
    assert_eq!(pagination.take_changed_page_size(), Some(20));
}

#[test]
fn keyboard_navigation_updates_pages() {
    let mut pagination = pagination();

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Right)
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 6);

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Home)
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), 1);

    assert_eq!(
        Component::handle_event(
            &mut pagination,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::End)
        ),
        EventPropagation::Stop
    );
    assert_eq!(pagination.current_page(), pagination.page_count());
}
