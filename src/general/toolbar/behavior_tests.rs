//! 工具条的释放、取消和无焦点键盘边界。
use super::*;
use crate::core::{EventCtx, KeyCode, Theme};

#[test]
fn full_press_release_click_sequence_emits_one_toolbar_action() {
    let mut toolbar = Toolbar::new(vec![ToolbarItem::toggle("toggle", "切换", 72.0)]);
    toolbar.update_transform(&crate::Transform2D::identity());
    let mut ctx = EventCtx::default();
    let point = Point::new(30.0, 20.0);
    let mut actions = 0;
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        Component::handle_event(&mut toolbar, &mut ctx, &event);
        actions += usize::from(toolbar.take_clicked_key().is_some());
    }
    assert_eq!(actions, 1);
    assert!(toolbar.items[0].active);
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_down(point));
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_click(point));
    assert_eq!(toolbar.take_clicked_key().as_deref(), Some("toggle"));
    assert!(!toolbar.items[0].active);
}

#[test]
fn native_click_clears_pressed_state_and_cancel_never_activates() {
    let mut toolbar = Toolbar::new(vec![ToolbarItem::button("save", "Save", 72.0)]);
    toolbar.update_transform(&crate::Transform2D::identity());
    let mut ctx = EventCtx::default();
    let point = Point::new(30.0, 20.0);
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_down(point));
    assert!(toolbar.pressed_key.is_some());
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_click(point));
    assert!(toolbar.pressed_key.is_none());
    assert_eq!(toolbar.take_clicked_key().as_deref(), Some("save"));
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_down(point));
    Component::cancel_pointer_interaction(&mut toolbar, &mut ctx);
    Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::pointer_up(point));
    assert!(toolbar.take_clicked_key().is_none());
}

#[test]
fn hovering_unfocused_toolbar_never_steals_space_or_enter() {
    let mut toolbar = Toolbar::new(vec![ToolbarItem::toggle("play", "Play", 72.0)]);
    toolbar.update_transform(&crate::Transform2D::identity());
    let mut ctx = EventCtx::default();
    Component::handle_event(
        &mut toolbar,
        &mut ctx,
        &UiEvent::pointer_move(Point::new(30.0, 20.0)),
    );
    for key in [KeyCode::Space, KeyCode::Enter] {
        assert_eq!(
            Component::handle_event(&mut toolbar, &mut ctx, &UiEvent::key_down(key)),
            EventPropagation::Continue
        );
        assert!(toolbar.take_clicked_key().is_none());
    }
}

#[test]
fn quiet_toolbar_uses_render_context_theme_and_consistent_icon_size() {
    let mut toolbar = Toolbar::with_config(
        vec![ToolbarItem::icon_button("save", SemanticIcon::Save, 32.0)],
        ToolbarConfig {
            appearance: ToolbarAppearance::Quiet,
            icon_size: 16.0,
            ..Default::default()
        },
    );
    toolbar.update_transform(&crate::Transform2D::identity());
    let theme = Theme::dark();
    let mut ctx = UIRenderContext::new_headless(200, 80, theme.clone());
    Component::render(&mut toolbar, &mut ctx);
    let vertices = &ctx.image_renderer.data.vertices;
    assert!(!vertices.is_empty());
    assert_eq!(vertices[0].color, theme.colors.text_primary);
    assert_eq!(vertices[1].position[0] - vertices[0].position[0], 16.0);
}
