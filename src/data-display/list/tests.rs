use super::*;
use crate::core::{Theme, UIRenderContext};

fn sample_list() -> List {
    List::new(ListConfig::new().bordered(true)).items([
        ListItem::meta(
            "player",
            ListItemMeta::new("Player")
                .avatar("P")
                .description("Controllable entity"),
        ),
        ListItem::new("camera", "MainCamera"),
        ListItem::meta(
            "locked",
            ListItemMeta::new("Locked")
                .avatar("L")
                .description("Unavailable"),
        )
        .disabled(true),
    ])
}

#[test]
fn list_renders_bordered_surface_rows_and_dividers() {
    let mut list = sample_list();
    let mut ctx = UIRenderContext::new_headless(420, 220, Theme::light());

    list.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 4,
        "list should render background rows and dividers: {fills:?}"
    );
    assert_eq!(list.local_bounds().height, list.row_height() * 3.0);
    assert!(
        fills
            .iter()
            .any(|entry| entry.color == Theme::light().colors.primary_disabled),
        "disabled avatar must use the disabled visual token"
    );
}

#[test]
fn list_hover_and_click_select_enabled_item() {
    let mut list = sample_list();

    assert_eq!(
        Component::handle_event(
            &mut list,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(20.0, 20.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(list.hovered_key(), Some("player"));

    assert_eq!(
        Component::handle_event(
            &mut list,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(20.0, 72.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(list.selected_key(), Some("camera"));
}

#[test]
fn list_disabled_item_does_not_select() {
    let mut list = sample_list();
    let disabled_y = list.row_height() * 2.0 + 12.0;

    assert_eq!(
        Component::handle_event(
            &mut list,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(20.0, disabled_y))
        ),
        EventPropagation::Stop
    );
    assert_eq!(list.selected_key(), None);
}

#[test]
fn empty_list_renders_empty_state_surface() {
    let mut list = List::new(ListConfig::new());
    let mut ctx = UIRenderContext::new_headless(420, 140, Theme::light());

    list.render(&mut ctx);

    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
    assert_eq!(list.local_bounds().height, EMPTY_HEIGHT);
}
