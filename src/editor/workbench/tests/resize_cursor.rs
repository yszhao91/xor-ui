//! 主/浮动共用Workbench的方向光标优先级；菜单/模态不能把指针透到分隔条。
use super::{fixture::*, *};
use crate::{CursorIcon, Theme, UIRenderContext, UiRuntime};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn hierarchy_handle(workbench: &EditorWorkbench) -> Point {
    let rect = workbench.dock_layout.panel_rect("hierarchy").unwrap();
    let (x, y) = workbench
        .transform
        .local_to_world(rect.right() + 2.0, rect.y + 55.0);
    Point::new(x, y)
}
#[test]
fn workbench_actual_split_hover_down_captured_move_and_escape_share_world_geometry() {
    let mut workbench = reference_workbench(1200.0, 780.0);
    workbench.transform.set_position(45.0, 65.0);
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let point = hierarchy_handle(&workbench);
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::ResizeHorizontal
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::pointer_move(Point::new(point.x + 90.0, point.y)))
            .cursor,
        CursorIcon::ResizeHorizontal
    );
    assert!(root(&mut runtime).dock_layout.is_resizing_split());
    let cancel = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(cancel.pointer_capture.is_none());
    assert_eq!(cancel.cursor, CursorIcon::Default);
    assert!(!root(&mut runtime).dock_layout.is_resizing_split());
}
#[test]
fn actual_menu_and_command_palette_reset_old_resize_cursor_and_block_background_split() {
    let mut workbench = reference_menu_workbench(1200.0, 780.0);
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    // 菜单变紧凑后仍取分隔条顶段，保证测试的确处在菜单外接屏障内。
    let point = Point::new(
        hierarchy_handle(&workbench).x,
        workbench.dock_layout.panel_rect("hierarchy").unwrap().y + 12.0,
    );
    let menu = menu_root_rect(&mut workbench, "file");
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::ResizeHorizontal
    );
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        menu.x + menu.width / 2.0,
        menu.y + menu.height / 2.0,
    )));
    assert!(!runtime.overlays().is_empty());
    let menu_overlay = runtime.overlays()[0].clone();
    assert!(!menu_overlay.modal && menu_overlay.blocks_input_below);
    assert!(
        menu_overlay.bounds.contains(point),
        "分隔条落在菜单外接屏障内：{menu_overlay:?}，point={point:?}"
    );
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::Default
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(!root(&mut runtime).dock_layout.is_resizing_split());
    assert!(
        runtime
            .overlays()
            .iter()
            .any(|overlay| overlay.id == menu_overlay.id),
        "仅屏障内Down不能当成菜单已关闭"
    );
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    root(&mut runtime).command_palette.open();
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    let opened = runtime.synchronize();
    assert_eq!(
        runtime.overlays().len(),
        2,
        "菜单与调色板应独立占有弹层：{:?}",
        runtime.overlays()
    );
    let palette_overlay = runtime
        .overlays()
        .iter()
        .find(|overlay| overlay.modal)
        .expect("真实调色板模态层")
        .id;
    assert_eq!(
        opened.cursor,
        CursorIcon::Default,
        "键盘/命令打开弹层不能残留resize指针"
    );
    let hover = runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(hover.cursor, CursorIcon::Default);
    assert!(!root(&mut runtime).dock_layout.is_resizing_split());
    let closed = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(closed.cursor, CursorIcon::Default);
    assert!(closed.closed_overlays.contains(&palette_overlay));
    assert!(!closed.closed_overlays.contains(&menu_overlay.id));
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(runtime.overlays()[0].id, menu_overlay.id);
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::Default,
        "顶层已关闭但原菜单仍必须阻挡分隔条"
    );
    assert!(!root(&mut runtime).dock_layout.is_resizing_split());
    let menu_closed = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(menu_closed.closed_overlays.contains(&menu_overlay.id));
    assert!(runtime.overlays().is_empty());
    assert_eq!(menu_closed.cursor, CursorIcon::Default);
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::ResizeHorizontal
    );
}

#[test]
fn declared_native_keyboard_opens_real_palette_and_clears_resize_cursor() {
    const SHORTCUTS: [EditorCommandShortcut; 1] = [EditorCommandShortcut::command(
        KeyCode::P,
        true,
        "help/command_palette",
    )];
    let mut workbench = reference_menu_workbench(1200.0, 780.0);
    workbench.profile.interaction.shortcuts = &SHORTCUTS;
    workbench.layout();
    workbench.update_transform(&Transform2D::identity());
    let point = hierarchy_handle(&workbench);
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::ResizeHorizontal
    );
    let mut keyboard =
        crate::core::KeyboardEvent::new(KeyCode::P, crate::core::KeyboardEventType::Down);
    keyboard.ctrl = true;
    keyboard.shift = true;
    let opened = runtime.dispatch_event(&UiEvent::Keyboard(keyboard));
    assert!(opened.consumed);
    assert_eq!(opened.cursor, CursorIcon::Default);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    runtime.synchronize();
    assert!(root(&mut runtime).command_palette.is_open());
    assert_eq!(runtime.overlays().len(), 1);
    assert!(runtime.overlays()[0].modal);
    assert!(runtime.overlays()[0].bounds.width > 0.0 && runtime.overlays()[0].bounds.height > 0.0);
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::Default
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(!root(&mut runtime).command_palette.is_open());
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        runtime.dispatch_event(&UiEvent::pointer_move(point)).cursor,
        CursorIcon::ResizeHorizontal
    );
}

#[test]
fn palette_modal_focus_trap_returns_to_actual_existing_input_without_changing_text() {
    let mut runtime = UiRuntime::new(reference_menu_workbench(1200.0, 780.0));
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    let (input, bounds) = root(&mut runtime).read_state(|state| {
        (
            state.project_search.id(),
            state
                .project_search
                .transform
                .local_rect_to_world(Component::local_bounds(&state.project_search)),
        )
    });
    assert!(bounds.width > 0.0 && bounds.height > 0.0);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        bounds.x + 20.0,
        bounds.y + bounds.height / 2.0,
    )));
    assert_eq!(runtime.focused(), Some(input));
    let value = root(&mut runtime).read_state(|state| state.project_search.value().to_owned());
    root(&mut runtime).command_palette.open();
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        780,
        Theme::light(),
    ));
    runtime.synchronize();
    let overlay = runtime
        .overlays()
        .iter()
        .find(|overlay| overlay.modal)
        .unwrap()
        .clone();
    assert_eq!(runtime.focused(), Some(overlay.owner));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(overlay.owner));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
    assert!(!root(&mut runtime).command_palette.is_open());
    assert_eq!(runtime.focused(), Some(input));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.project_search.value().to_owned()),
        value
    );
}
