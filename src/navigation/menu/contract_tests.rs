//! 原组件事件链验证键盘、真实窗口尺寸、滚动和动态菜单状态。
use super::*;
use crate::core::Theme;
fn press(menu: &mut Menu, ctx: &mut EventCtx, key: KeyCode) {
    assert_eq!(
        Component::handle_event(menu, ctx, &UiEvent::key_down(key)),
        EventPropagation::Stop
    );
}
#[test]
fn professional_menu_keyboard_skips_separators_and_preserves_commands() {
    let mut menu = Menu::horizontal(vec![MenuItem::new("file", "文件").children(vec![
        MenuItem::separator(),
        MenuItem::new("disabled", "不可用").disabled(true),
        MenuItem::new("direction", "方向").children(vec![
            MenuItem::new("scene/horizontal", "水平"),
            MenuItem::new("vertical", "垂直"),
        ]),
    ])])
    .open_key(Some("file"));
    let mut ctx = EventCtx::default();
    press(&mut menu, &mut ctx, KeyCode::Down);
    assert_eq!(menu.hovered_key.as_deref(), Some("direction"));
    press(&mut menu, &mut ctx, KeyCode::Right);
    assert_eq!(menu.open_panels().len(), 2);
    press(&mut menu, &mut ctx, KeyCode::Left);
    assert_eq!(menu.open_panels().len(), 1);
    press(&mut menu, &mut ctx, KeyCode::Right);
    press(&mut menu, &mut ctx, KeyCode::Down);
    press(&mut menu, &mut ctx, KeyCode::Enter);
    assert_eq!(
        menu.take_clicked_key().as_deref(),
        Some("file/direction/vertical")
    );
    menu.set_open_key(Some("file"));
    press(&mut menu, &mut ctx, KeyCode::Down);
    press(&mut menu, &mut ctx, KeyCode::Right);
    press(&mut menu, &mut ctx, KeyCode::Enter);
    assert_eq!(menu.take_clicked_key().as_deref(), Some("scene/horizontal"));
    menu.set_open_key(Some("file"));
    press(&mut menu, &mut ctx, KeyCode::Escape);
    assert!(menu.current_open_key().is_none());
}
#[test]
fn professional_menu_scrolls_last_row_and_uses_logical_viewport_at_high_dpi() {
    let mut menu = Menu::horizontal(vec![
        MenuItem::new("file", "文件").children(
            (0..40)
                .map(|i| MenuItem::new(format!("item{i}"), "长列表命令"))
                .collect(),
        ),
    ])
    .open_key(Some("file"));
    let mut render = UIRenderContext::new_headless(400, 140, Theme::dark());
    render.scale_factor = 2.0;
    Component::render(&mut menu, &mut render);
    assert_eq!(menu.viewport.unwrap().width, 400.0);
    assert!(menu.command_rect("file/item39").is_none());
    let mut ctx = EventCtx::default();
    press(&mut menu, &mut ctx, KeyCode::End);
    let row = menu.command_rect("file/item39").expect("End须滚动到末行");
    assert!(row.y >= 4.0 && row.bottom() <= 136.0);
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(row.x + 1.0, row.y + row.height / 2.0)),
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("file/item39"));
}
#[test]
fn professional_menu_cascade_avoids_window_edges_and_rechecks_disabled_state() {
    let mut menu = Menu::horizontal(vec![MenuItem::new("file", "文件").width(64.0).children(
        vec![MenuItem::new("create", "创建").children(vec![MenuItem::new("light", "点光源")])],
    )])
    .position(420.0, 250.0)
    .open_key(Some("file"));
    menu.update_transform(&crate::core::transform::Transform2D::identity());
    let mut render = UIRenderContext::new_headless(500, 300, Theme::light());
    Component::render(&mut menu, &mut render);
    let branch = menu.command_rect("file/create").unwrap();
    let mut ctx = EventCtx::default();
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_move(Point::new(branch.x + 10.0, branch.y + 16.0)),
    );
    let view = menu.viewport.unwrap();
    assert_eq!(menu.open_panels().len(), 2);
    for panel in menu.open_panels() {
        assert!(panel.rect.x >= view.x + 4.0 && panel.rect.right() <= view.right() - 4.0);
        assert!(panel.rect.y >= view.y + 4.0 && panel.rect.bottom() <= view.bottom() - 4.0);
    }
    let row = menu.command_rect("file/create/light").unwrap();
    menu.items[0].children[0].children[0].disabled = true;
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(row.right() - 1.0, row.y + 16.0)),
    );
    assert!(
        menu.take_clicked_key().is_none(),
        "动态禁用必须立即影响命中"
    );
}
#[test]
fn professional_menu_old_item_shape_defaults_new_presentation_fields() {
    let mut value = serde_json::to_value(MenuItem::new("save", "保存")).unwrap();
    let fields = value.as_object_mut().unwrap();
    for key in ["separator", "danger", "checked"] {
        fields.remove(key);
    }
    let item: MenuItem = serde_json::from_value(value).unwrap();
    assert!(!item.separator && !item.danger && !item.checked);
}
