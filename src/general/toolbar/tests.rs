use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn toolbar() -> Toolbar {
    Toolbar::new(vec![
        ToolbarItem::button("move", "Move", 72.0),
        ToolbarItem::separator(),
        ToolbarItem::toggle("play", "Play", 64.0),
        ToolbarItem::button("delete", "Delete", 76.0).disabled(true),
    ])
    .position(20.0, 30.0)
}

#[test]
fn toolbar_clicks_enabled_items_from_world_coordinates() {
    let mut toolbar = toolbar();
    toolbar.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut toolbar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(142.0, 245.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(toolbar.take_clicked_key().as_deref(), Some("move"));

    assert_eq!(
        Component::handle_event(
            &mut toolbar,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(300.0, 245.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(toolbar.clicked_key(), None);
}

#[test]
fn toolbar_toggle_updates_active_state_and_renders_buttons() {
    let mut toolbar = toolbar();
    toolbar.update_transform(&Transform2D::identity());
    let mut ctx = UIRenderContext::new_headless(360, 120, Theme::light());

    Component::handle_event(
        &mut toolbar,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(145.0, 45.0)),
    );
    assert!(
        toolbar
            .items
            .iter()
            .find(|item| item.key == "play")
            .is_some_and(|item| item.active)
    );

    Component::render(&mut toolbar, &mut ctx);
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| (entry.rect.width - 72.0).abs() <= 0.01)
    );
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| (entry.rect.height - 20.0).abs() <= 0.01)
    );
}

#[test]
fn toolbar_places_end_actions_against_the_trailing_edge() {
    let toolbar = Toolbar::new(vec![
        ToolbarItem::toggle("move", "Move", 72.0),
        ToolbarItem::separator().placement(ToolbarItemPlacement::End),
        ToolbarItem::toggle("play", "Play", 64.0).placement(ToolbarItemPlacement::End),
    ])
    .size(500.0, 44.0);

    let move_rect = toolbar.item_rect("move").expect("move rect");
    let play_rect = toolbar.item_rect("play").expect("play rect");

    assert!((move_rect.x - toolbar.config.padding_x).abs() <= 0.01);
    assert!((play_rect.right() - (toolbar.size.0 - toolbar.config.padding_x)).abs() <= 0.01);
    assert!(play_rect.x > move_rect.right() + 200.0);
}
