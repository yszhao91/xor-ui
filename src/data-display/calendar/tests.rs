//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::dates::days_in_month;
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn calendar() -> Calendar {
    Calendar::month(2026, 6).today(CalendarDate::new(2026, 6, 20))
}

#[test]
fn month_calendar_renders_surface_header_and_cells() {
    let mut calendar = calendar();
    let mut ctx = UIRenderContext::new_headless(420, 360, Theme::light());

    Component::render(&mut calendar, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= DEFAULT_WIDTH));
    assert!(
        fills.iter().any(|fill| {
            (fill.rect.height - HEADER_HEIGHT).abs() <= 0.01 && fill.color[3] > 0.0
        })
    );
    assert!(
        fills
            .iter()
            .filter(|fill| fill.rect.width > 20.0 && fill.rect.height > 20.0)
            .count()
            >= 42
    );
}

#[test]
fn click_date_selects_and_reports_clicked_date_from_world_coordinates() {
    let mut calendar = calendar().position(20.0, 30.0);
    calendar.update_transform(&Transform2D::translate(100.0, 200.0));
    let first_day = calendar
        .date_rects()
        .into_iter()
        .find(|(date, _, _)| *date == CalendarDate::new(2026, 6, 1))
        .expect("date cell");
    let point = Point::new(120.0 + first_day.2.x + 4.0, 230.0 + first_day.2.y + 4.0);

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        calendar.selected_date(),
        Some(CalendarDate::new(2026, 6, 1))
    );
    assert_eq!(
        calendar.take_clicked_date(),
        Some(CalendarDate::new(2026, 6, 1))
    );
}

#[test]
fn navigation_buttons_change_view_month_and_today_selects_today() {
    let mut calendar = calendar();

    let next = calendar.next_rect();
    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(next.x + 4.0, next.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!((calendar.view_year, calendar.view_month), (2026, 7));

    let prev = calendar.prev_rect();
    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(prev.x + 4.0, prev.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!((calendar.view_year, calendar.view_month), (2026, 6));

    let today = calendar.today_rect();
    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(today.x + 4.0, today.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        calendar.selected_date(),
        Some(CalendarDate::new(2026, 6, 20))
    );
}

#[test]
fn year_mode_click_month_switches_to_month_mode() {
    let mut calendar = calendar().mode(CalendarMode::Year);
    let july = calendar
        .month_rects()
        .into_iter()
        .find(|(month, _)| *month == 7)
        .expect("month cell")
        .1;

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(july.x + 4.0, july.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(calendar.config.mode, CalendarMode::Month);
    assert_eq!(calendar.view_month, 7);
    assert_eq!(calendar.take_clicked_month(), Some(7));
}

#[test]
fn keyboard_moves_selected_date_across_months() {
    let mut calendar = Calendar::month(2026, 3).selected(CalendarDate::new(2026, 3, 1));

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Left)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        calendar.selected_date(),
        Some(CalendarDate::new(2026, 2, 28))
    );
    assert_eq!((calendar.view_year, calendar.view_month), (2026, 2));

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Down)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        calendar.selected_date(),
        Some(CalendarDate::new(2026, 3, 7))
    );
}

#[test]
fn mode_button_toggles_between_month_and_year() {
    let mut calendar = calendar();
    let mode = calendar.mode_rect();

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(mode.x + 4.0, mode.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(calendar.config.mode, CalendarMode::Year);

    assert_eq!(
        Component::handle_event(
            &mut calendar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(mode.x + 4.0, mode.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(calendar.config.mode, CalendarMode::Month);
}

#[test]
fn date_math_handles_leap_years() {
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(
        add_days(CalendarDate::new(2024, 3, 1), -1),
        CalendarDate::new(2024, 2, 29)
    );
}
