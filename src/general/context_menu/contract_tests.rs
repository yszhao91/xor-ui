//! 原右键菜单的多级真实事件、窗口避让与滚动合同。
use super::*;
use crate::core::Theme;

#[test]
fn nested_context_menu_surface_escapes_field_clip_and_restores_parent_clip() {
    for scale in [1.0, 1.5, 2.0] {
        let mut ctx =
            UIRenderContext::new_headless_with_scale_factor(400, 300, scale, Theme::light());
        let ancestor = Rect::new(10.0, 10.0, 60.0, 32.0);
        ctx.push_clip(ancestor);
        let mut menu = ContextMenu::new(vec![
            ContextMenuItem::new("copy", "复制").shortcut("Ctrl+C"),
        ]);
        menu.open_at(Point::new(40.0, 20.0));
        menu.update_transform(&crate::Transform2D::identity());
        Component::render(&mut menu, &mut ctx);
        assert_eq!(ctx.current_clip(), Some(ancestor));
        let surfaces = ctx
            .ordered_render_segments()
            .into_iter()
            .filter(|segment| {
                segment.z_index >= RenderLayer::POPOVER.z_index() && !segment.shape.is_empty()
            })
            .collect::<Vec<_>>();
        assert!(!surfaces.is_empty());
        assert!(
            surfaces
                .iter()
                .any(|segment| segment.clip == Some(Rect::new(0.0, 0.0, 400.0, 300.0)))
        );
        assert!(
            surfaces
                .iter()
                .all(|segment| segment.clip != Some(ancestor))
        );
    }
}
fn press(menu: &mut ContextMenu, ctx: &mut EventCtx, key: KeyCode) {
    assert_eq!(
        Component::handle_event(menu, ctx, &UiEvent::key_down(key)),
        EventPropagation::Stop
    );
}
#[test]
fn professional_context_menu_keyboard_enters_multiple_levels_and_left_closes_child() {
    let mut menu = ContextMenu::new(vec![
        ContextMenuItem::separator(),
        ContextMenuItem::new("off", "不可用").disabled(true),
        ContextMenuItem::new("create", "创建").children(vec![
            ContextMenuItem::new("light", "光源").children(vec![
                ContextMenuItem::new("point", "点光源"),
                ContextMenuItem::new("scene/sun", "太阳"),
            ]),
        ]),
    ]);
    menu.open_at(Point::new(20.0, 20.0));
    let mut ctx = EventCtx::default();
    press(&mut menu, &mut ctx, KeyCode::Down);
    assert_eq!(menu.hovered_key(), Some("create"));
    press(&mut menu, &mut ctx, KeyCode::Enter);
    assert!(menu.clicked_key().is_none(), "分支不能执行命令");
    press(&mut menu, &mut ctx, KeyCode::Right);
    assert_eq!(menu.panels().len(), 3);
    press(&mut menu, &mut ctx, KeyCode::Left);
    assert_eq!(menu.panels().len(), 2);
    press(&mut menu, &mut ctx, KeyCode::Right);
    press(&mut menu, &mut ctx, KeyCode::Enter);
    assert_eq!(
        menu.take_clicked_key().as_deref(),
        Some("create/light/point")
    );
    menu.open_at(Point::new(20.0, 20.0));
    for key in [
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Right,
        KeyCode::Down,
        KeyCode::Enter,
    ] {
        press(&mut menu, &mut ctx, key);
    }
    assert_eq!(menu.take_clicked_key().as_deref(), Some("scene/sun"));
}
#[test]
fn professional_context_menu_actual_viewport_scroll_and_same_row_edge_hit() {
    let mut menu = ContextMenu::new(
        (0..40)
            .map(|i| ContextMenuItem::new(format!("item{i}"), "菜单命令"))
            .collect(),
    );
    menu.open_at(Point::new(480.0, 290.0));
    let mut render = UIRenderContext::new_headless(500, 300, Theme::dark());
    render.scale_factor = 1.5;
    Component::render(&mut menu, &mut render);
    let panel = menu.panels().remove(0);
    assert!(panel.rect.right() <= 496.0 && panel.rect.bottom() <= 296.0);
    assert_eq!(menu.viewport.unwrap().width, 500.0);
    assert!(menu.command_rect("item39").is_none());
    let mut ctx = EventCtx::default();
    press(&mut menu, &mut ctx, KeyCode::End);
    let row = menu.command_rect("item39").unwrap();
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(row.right() - 1.0, row.y + 16.0)),
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("item39"));
}
#[test]
fn professional_context_menu_separator_click_has_no_command_and_explicit_command_wins() {
    let mut menu = ContextMenu::new(vec![
        ContextMenuItem::separator(),
        ContextMenuItem::new("group", "组").children(vec![
            ContextMenuItem::new("leaf", "叶").command("custom/action"),
        ]),
    ]);
    menu.open_at(Point::new(20.0, 20.0));
    let mut ctx = EventCtx::default();
    let separator = menu.panels()[0].rows[0].1;
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(separator.x + 10.0, separator.y + 4.0)),
    );
    assert!(menu.is_open() && menu.clicked_key().is_none());
    press(&mut menu, &mut ctx, KeyCode::Down);
    press(&mut menu, &mut ctx, KeyCode::Right);
    let row = menu.command_rect("custom/action").unwrap();
    Component::handle_event(
        &mut menu,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(row.x + 1.0, row.y + 16.0)),
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("custom/action"));
}

#[test]
fn professional_context_menu_registers_and_expands_overlay_in_the_same_event() {
    let menu = ContextMenu::new(vec![
        ContextMenuItem::new("create", "创建")
            .children(vec![ContextMenuItem::new("light", "光源")]),
    ])
    .size(700.0, 400.0);
    let mut runtime = crate::core::UiRuntime::new(menu);
    runtime.dispatch_event(&UiEvent::Pointer(crate::core::PointerEvent {
        x: 40.0,
        y: 50.0,
        button: PointerButton::Right,
        event_type: PointerPhase::Click,
        modifiers: Default::default(),
    }));
    assert_eq!(runtime.overlays().len(), 1, "首个打开事件就必须注册覆盖层");
    let original = runtime.overlays()[0].bounds;
    let menu = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ContextMenu>()
        .unwrap();
    let branch = menu.panels()[0].rows[0].1;
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        branch.x + 10.0,
        branch.y + 16.0,
    )));
    assert!(
        runtime.overlays()[0].bounds.right() > original.right(),
        "级联悬停的同一事件应更新覆盖范围"
    );
}
