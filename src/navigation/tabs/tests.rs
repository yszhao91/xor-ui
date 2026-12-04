use super::*;
use crate::core::{Theme, UiRuntime};

fn overflowing_tabs() -> Tabs {
    let items = (0..8)
        .map(|index| Tab::new(format!("tab-{index}"), format!("Component {index}")))
        .collect();
    let mut tabs = Tabs::new(TabsConfig::default(), items);
    tabs.size = (240.0, 46.0);
    tabs
}

#[test]
fn horizontal_overflow_renders_explicit_navigation_controls() {
    let mut tabs = overflowing_tabs();
    let mut ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    Component::render(&mut tabs, &mut ctx);

    let controls = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| {
            entry.color == Theme::light().colors.bg_container
                && (entry.rect.width - Tabs::OVERFLOW_CONTROL_WIDTH).abs() <= 0.01
                && (entry.rect.height - 46.0).abs() <= 0.01
        })
        .count();

    assert_eq!(controls, 2);
}

#[test]
fn horizontal_overflow_controls_scroll_in_both_directions() {
    let mut tabs = overflowing_tabs();
    let mut ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    Component::render(&mut tabs, &mut ctx);

    let right = UiEvent::pointer_click(Point::new(208.0, 23.0));
    assert!(matches!(
        tabs.handle_event_internal(&right),
        Some(TabEvent::Scroll(TabScrollDirection::Right))
    ));
    assert!(tabs.scroll_offset < 0.0);

    let after_right = tabs.scroll_offset;
    let left = UiEvent::pointer_click(Point::new(32.0, 23.0));
    assert!(matches!(
        tabs.handle_event_internal(&left),
        Some(TabEvent::Scroll(TabScrollDirection::Left))
    ));
    assert!(tabs.scroll_offset > after_right);
}

#[test]
fn hover_requests_redraw_through_the_runtime_contract() {
    let tabs = overflowing_tabs();
    let mut runtime = UiRuntime::new(tabs);
    let mut render_ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    runtime.render(&mut render_ctx);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(60.0, 23.0)));

    assert!(outcome.redraw_requested);
}

#[test]
fn pending_tab_insertion_does_not_apply_old_hit_regions() {
    let mut tabs = Tabs::new(TabsConfig::default(), vec![Tab::new("first", "First")]);
    tabs.set_bounds(Rect::new(0.0, 0.0, 360.0, 100.0));
    let mut renderer = UIRenderContext::new_headless(360, 100, Theme::light());
    Component::render(&mut tabs, &mut renderer);
    // 外部可以在两次绘制之间更新公开标签列表，输入不得越界或选错对象。
    tabs.tabs.push(Tab::new("second", "Second"));
    let event = UiEvent::pointer_move(Point::new(300.0, 12.0));
    assert!(tabs.handle_event_internal(&event).is_none());
}
