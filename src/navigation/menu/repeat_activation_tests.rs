//! 真实 Runtime 中进入子菜单的长按确认不得顺带执行叶命令。
use super::*;
use crate::{KeyboardEvent, KeyboardEventType, Transform2D, UiRuntime};

fn menu(runtime: &mut UiRuntime) -> &mut Menu {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn draw(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(640, 480, Theme::light()));
}

fn dispatch(runtime: &mut UiRuntime, event: UiEvent, consumed: bool) {
    let outcome = runtime.dispatch_event(&event);
    assert_eq!(outcome.consumed, consumed);
    assert!(outcome.application_actions.is_empty());
    assert!(outcome.clipboard_commands.is_empty());
}

fn repeated(key: KeyCode) -> UiEvent {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.repeat = true;
    UiEvent::Keyboard(event)
}

fn exercise(confirm: KeyCode) {
    let mut value = Menu::horizontal(vec![
        MenuItem::new("blocked", "禁用菜单")
            .disabled(true)
            .children(vec![MenuItem::new("wrong/action", "禁用命令")]),
        MenuItem::new("file", "文件").children(vec![
            MenuItem::separator(),
            MenuItem::new("disabled", "禁用分支").disabled(true),
            MenuItem::new("create", "创建").children(vec![
                MenuItem::new("off", "禁用叶项").disabled(true),
                MenuItem::separator(),
                MenuItem::new("original/action", "原动作"),
                MenuItem::new("other", "另一动作"),
            ]),
        ]),
    ])
    .position(24.0, 24.0);
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    draw(&mut runtime);

    // 未展开时仍沿原 Continue，不把关闭菜单变成全局确认键屏障。
    dispatch(&mut runtime, repeated(confirm), false);
    assert!(menu(&mut runtime).clicked_key().is_none());
    assert!(runtime.overlays().is_empty());
    dispatch(&mut runtime, UiEvent::key_down(KeyCode::F10), true);
    draw(&mut runtime);
    assert_eq!(menu(&mut runtime).current_open_key(), Some("file"));
    assert_eq!(menu(&mut runtime).hovered_key.as_deref(), Some("create"));
    assert_eq!(menu(&mut runtime).focused_panel, 0);
    assert!(menu(&mut runtime).command_rect("file/create").is_some());
    assert_eq!(runtime.overlays().len(), 1);
    assert!(menu(&mut runtime).clicked_key().is_none());
    dispatch(&mut runtime, UiEvent::key_up(KeyCode::F10), false);

    // 本次 fresh Down 只进入分支，子菜单的首个可用叶项尚未执行。
    dispatch(&mut runtime, UiEvent::key_down(confirm), true);
    draw(&mut runtime);
    assert_eq!(menu(&mut runtime).focused_panel, 1);
    assert_eq!(
        menu(&mut runtime).open_path.as_slice(),
        &["create".to_string()]
    );
    assert_eq!(
        menu(&mut runtime).hovered_key.as_deref(),
        Some("original/action")
    );
    assert!(menu(&mut runtime).command_rect("original/action").is_some());
    assert!(menu(&mut runtime).clicked_key().is_none());

    // 只读原命令输出槽；不能提前 take 掉误投命令再声称队列为空。
    for _ in 0..3 {
        dispatch(&mut runtime, repeated(confirm), true);
        assert!(
            menu(&mut runtime).clicked_key().is_none(),
            "主菜单长按进入分支的确认键不能执行首个叶命令"
        );
        assert_eq!(menu(&mut runtime).current_open_key(), Some("file"));
        assert_eq!(menu(&mut runtime).focused_panel, 1);
        assert_eq!(runtime.overlays().len(), 1);
    }

    // 原导航 repeat、禁用/分隔跳过保持；下方 fresh 确认保绝对命令映射。
    dispatch(&mut runtime, repeated(KeyCode::Down), true);
    assert_eq!(menu(&mut runtime).hovered_key.as_deref(), Some("other"));
    dispatch(&mut runtime, repeated(KeyCode::Up), true);
    assert_eq!(
        menu(&mut runtime).hovered_key.as_deref(),
        Some("original/action")
    );
    dispatch(&mut runtime, UiEvent::key_up(confirm), false);
    assert!(menu(&mut runtime).clicked_key().is_none());
    dispatch(&mut runtime, UiEvent::key_down(confirm), true);
    assert_eq!(menu(&mut runtime).clicked_key(), Some("original/action"));
    assert!(menu(&mut runtime).current_open_key().is_none());
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        menu(&mut runtime).take_clicked_key().as_deref(),
        Some("original/action")
    );
    assert!(menu(&mut runtime).take_clicked_key().is_none());
    assert!(runtime.focused().is_none());
}

#[test]
fn menu_repeat_enter_does_not_confirm_freshly_entered_submenu() {
    exercise(KeyCode::Enter);
}

#[test]
fn menu_repeat_space_does_not_confirm_freshly_entered_submenu() {
    exercise(KeyCode::Space);
}
