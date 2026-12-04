use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

#[test]
fn icon_slot_uses_disabled_tint_and_keeps_clicks_on_the_same_command() {
    let mut menu = Menu::horizontal(vec![MenuItem::new("file", "文件").children(vec![
            MenuItem::new("save", "保存").icon(crate::core::SemanticIcon::Save).disabled(true),
            MenuItem::new("open", "打开").icon(crate::core::SemanticIcon::Open),
        ])])
    .open_key(Some("file"));
    let mut render = UIRenderContext::new_headless(320, 160, Theme::light());
    Component::render(&mut menu, &mut render);
    assert_eq!(
        render.image_renderer.data.vertices.len(),
        8,
        "顶部标题不挤占箭头槽，弹层仍保留两个菜单图标"
    );
    let colors = menu.colors(&Theme::light());
    assert_eq!(
        render.image_renderer.data.vertices[0].color,
        colors.disabled_text
    );
    assert_eq!(
        render.image_renderer.data.vertices[4].color,
        Theme::light().colors.text_primary
    );
    assert!(render.has_render_layer(RenderLayer::POPOVER));

    let mut event = crate::core::EventCtx::default();
    Component::handle_event(
        &mut menu,
        &mut event,
        &UiEvent::pointer_click(Point::new(14.0, 52.0)),
    );
    assert!(menu.take_clicked_key().is_none(), "禁用图标槽不能执行命令");
    Component::handle_event(
        &mut menu,
        &mut event,
        &UiEvent::pointer_click(Point::new(14.0, 80.0)),
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("file/open"));
}

fn menu() -> Menu {
    Menu::horizontal(vec![
        MenuItem::new("file", "File")
            .width(64.0)
            .children(vec![MenuItem::new("new", "New Scene")]),
        MenuItem::new("edit", "Edit").width(64.0),
    ])
    .position(20.0, 30.0)
}

#[test]
fn menu_opens_and_reports_child_clicks_from_world_coordinates() {
    let mut menu = menu();
    menu.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(152.0, 248.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.current_open_key(), Some("file"));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(142.0, 282.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.current_open_key(), None);
    assert_eq!(menu.take_clicked_key().as_deref(), Some("file/new"));
}

#[test]
fn menu_opens_cascading_branch_and_reports_absolute_leaf_command() {
    let mut menu = Menu::horizontal(vec![
        MenuItem::new("constraints", "约束")
            .width(64.0)
            .children(vec![MenuItem::new("direction", "方向").children(vec![
                MenuItem::new("sketch/constraint/horizontal", "水平"),
            ])]),
    ])
    .position(20.0, 30.0);
    menu.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut ctx = crate::core::EventCtx::default();

    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(152.0, 248.0)),
    );
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(142.0, 282.0)),
    );
    assert_eq!(menu.current_open_key(), Some("constraints"));

    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(320.0, 282.0)),
    );
    assert_eq!(
        menu.take_clicked_key().as_deref(),
        Some("sketch/constraint/horizontal")
    );
    assert_eq!(menu.current_open_key(), None);
}

#[test]
fn outside_click_closes_menu_without_consuming_event() {
    let mut menu = menu();
    menu.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(menu);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(152.0, 248.0)));
    assert_eq!(runtime.overlays().len(), 1);

    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(10.0, 10.0)));
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Menu>()
            .unwrap()
            .current_open_key(),
        None
    );
}

#[test]
fn open_dropdown_padding_click_stays_inside_menu() {
    let mut menu = menu().open_key(Some("file"));
    menu.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(122.0, 264.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.current_open_key(), Some("file"));
}

#[test]
fn tab_closes_menu_without_consuming_focus_change() {
    let mut runtime = crate::core::UiRuntime::new(menu());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(32.0, 46.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Menu>()
            .unwrap()
            .current_open_key(),
        None
    );
}

#[test]
fn menu_renders_dropdown_surface_when_open() {
    let mut menu = menu().open_key(Some("file"));
    let mut ctx = UIRenderContext::new_headless(320, 160, Theme::light());

    Component::render(&mut menu, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.rect.width == 184.0)
    );
    assert!(ctx.has_render_layer(RenderLayer::POPOVER));
}

#[test]
fn auto_menu_uses_dark_popover_tokens_for_dropdown() {
    let theme = Theme::dark();
    crate::core::set_theme(theme.clone());
    let mut menu = menu().open_key(Some("file"));
    let mut ctx = UIRenderContext::new_headless(320, 160, theme.clone());

    Component::render(&mut menu, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| { entry.rect.width == 184.0 && entry.color == theme.colors.bg_popover })
    );
    crate::core::reset_theme();
}
