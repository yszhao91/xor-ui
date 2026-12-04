//! 同一 Runtime 中的文本菜单、剪贴板、历史、焦点与弹层边界。
use super::*;
use crate::{ClipboardCommand, PointerEvent, UiRuntime, WindowEvent};

fn input(runtime: &mut UiRuntime) -> &mut Input {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn runtime(config: InputConfig) -> UiRuntime {
    let mut runtime = UiRuntime::new(Input::new(config).position(60.0, 30.0).size(240.0, 32.0));
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(420, 360, Theme::light()));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&shortcut(KeyCode::A));
    runtime
}
fn right(point: Point) -> UiEvent {
    UiEvent::Pointer(PointerEvent {
        x: point.x,
        y: point.y,
        event_type: PointerPhase::Down,
        button: PointerButton::Right,
        modifiers: Default::default(),
    })
}
fn open(runtime: &mut UiRuntime) {
    runtime.dispatch_event(&right(Point::new(120.0, 46.0)));
    runtime.render(&mut UIRenderContext::new_headless(420, 360, Theme::light()));
    assert_eq!(runtime.overlays().len(), 1);
    assert!(input(runtime).text_context_menu_is_open());
}

#[test]
fn context_copy_cut_and_undo_reuse_same_selection_clipboard_and_history() {
    let mut runtime = runtime(InputConfig::new().value("中文👩‍💻"));
    let id = input(&mut runtime).id();
    open(&mut runtime);
    let menu = input(&mut runtime).context_menu.as_ref().unwrap();
    for (key, icon) in [("cut", SemanticIcon::Cut), ("copy", SemanticIcon::Copy)] {
        assert_eq!(
            menu.items.iter().find(|item| item.key == key).unwrap().icon,
            Some(icon)
        );
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home)); // 首个可用项剪切。
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down)); // 复制。
    let copied = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        copied.clipboard_commands,
        vec![ClipboardCommand::Write("中文👩‍💻".into())]
    );
    assert_eq!(copied.focused, Some(id));
    assert_eq!(input(&mut runtime).value(), "中文👩‍💻");
    assert!(runtime.overlays().is_empty());
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(input(&mut runtime).value(), "");
    runtime.dispatch_event(&shortcut(KeyCode::Z));
    assert_eq!(input(&mut runtime).value(), "中文👩‍💻");
    assert_eq!(
        input(&mut runtime).selected_text().as_deref(),
        Some("中文👩‍💻")
    );
}

#[test]
fn readonly_and_password_menu_never_expose_forbidden_actions() {
    for config in [
        InputConfig::new().value("只读").read_only(true),
        InputConfig {
            input_type: InputType::Password,
            value: "secret".into(),
            ..Default::default()
        },
    ] {
        let mut runtime = runtime(config);
        open(&mut runtime);
        let menu = input(&mut runtime).context_menu.as_ref().unwrap();
        for key in ["undo", "redo", "cut"] {
            assert!(
                menu.items
                    .iter()
                    .find(|item| item.key == key)
                    .unwrap()
                    .disabled
            );
        }
        let password = input(&mut runtime).config.input_type == InputType::Password;
        let menu = input(&mut runtime).context_menu.as_ref().unwrap();
        assert_eq!(
            menu.items
                .iter()
                .find(|item| item.key == "copy")
                .unwrap()
                .disabled,
            password
        );
        assert_eq!(
            menu.items
                .iter()
                .find(|item| item.key == "paste")
                .unwrap()
                .disabled,
            !password
        );
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        assert!(!input(&mut runtime).text_context_menu_is_open());
    }
}

#[test]
fn menu_closed_by_tab_escape_or_window_blur_preserves_text_and_releases_overlay() {
    for event in [
        UiEvent::key_down(KeyCode::Tab),
        UiEvent::key_down(KeyCode::Escape),
        UiEvent::Window(WindowEvent::Unfocused),
    ] {
        let mut runtime = runtime(InputConfig::new().value("原值"));
        open(&mut runtime);
        runtime.dispatch_event(&event);
        runtime.render(&mut UIRenderContext::new_headless(420, 360, Theme::light()));
        assert!(runtime.overlays().is_empty());
        assert!(!input(&mut runtime).text_context_menu_is_open());
        assert_eq!(input(&mut runtime).value(), "原值");
    }
}

#[test]
fn menu_keyboard_paste_requests_system_clipboard_and_keeps_input_owner() {
    let mut runtime = runtime(InputConfig::new().value("replace"));
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    let paste = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(paste.clipboard_commands, vec![ClipboardCommand::Read]);
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "粘贴结果".into(),
    )));
    assert_eq!(input(&mut runtime).value(), "粘贴结果");
    runtime.dispatch_event(&shortcut(KeyCode::Z));
    assert_eq!(input(&mut runtime).value(), "replace");
}

#[test]
fn search_wrapper_visits_popup_without_applying_input_transform_twice() {
    let wrapper = crate::InputSearch::with_placeholder("搜索");
    let mut runtime = UiRuntime::new(wrapper);
    runtime.root_mut().transform_mut().set_position(60.0, 30.0);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(420, 360, Theme::light()));
    runtime.dispatch_event(&right(Point::new(120.0, 46.0)));
    runtime.render(&mut UIRenderContext::new_headless(420, 360, Theme::light()));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
    let wrapper = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<crate::InputSearch>()
        .unwrap();
    assert_eq!(
        wrapper.input.transform.local_to_world(0.0, 0.0),
        (60.0, 30.0)
    );
    assert!(!wrapper.input.text_context_menu_is_open());
}

#[test]
fn menu_rechecks_readonly_state_before_executing_previously_enabled_cut() {
    let mut runtime = runtime(InputConfig::new().value("不能误剪切"));
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    input(&mut runtime).config.read_only = true;
    let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(input(&mut runtime).value(), "不能误剪切");
    assert!(result.clipboard_commands.is_empty());
}
