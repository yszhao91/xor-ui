//! 原日志目标、菜单与筛选来源回归；不得借用根 UUID 操作其它面板。
use super::*;
use crate::{EditCommand, MenuItem};

fn menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", "编辑").children(
            [
                "undo",
                "redo",
                "cut",
                "copy",
                "paste",
                "select_all",
                "delete",
            ]
            .into_iter()
            .map(|key| MenuItem::new(key, key))
            .collect(),
        ),
    ]
}
fn text_fixture(message: &str) -> (UiRuntime, Rect) {
    fixture_with_profile(
        message,
        EditorWorkbenchProfile {
            compact_shell: true,
            menu_factory: Some(menus),
            ..Default::default()
        },
    )
}
fn select_all(runtime: &mut UiRuntime, rect: Rect) {
    let body = panels::output_log::row_viewport(rect).bounds;
    let point = Point::new(body.x + 75., body.y + 10.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    shortcut(runtime, KeyCode::A);
}
fn menu(runtime: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    let rect = root(runtime).menu.command_rect(key).expect(key);
    let point = Point::new(rect.x + 8., rect.y + rect.height / 2.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point))
}
fn palette(runtime: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    let mut event = KeyboardEvent::new(KeyCode::P, KeyboardEventType::Down);
    event.ctrl = true;
    event.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
    assert!(root(runtime).command_palette.is_open());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new(key)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter))
}

#[test]
fn output_body_copy_uses_one_original_owner_across_platform_menu_and_palette() {
    let (mut runtime, rect) = text_fixture("原日志🧩\n下一行");
    select_all(&mut runtime, rect);
    let id = root(&mut runtime).read_state(|s| s.output_log.edit_target_id());
    assert_eq!(runtime.focused(), Some(id));
    assert_ne!(id, root(&mut runtime).component_id);
    let expected = vec![ClipboardCommand::Write("Engine\t原日志🧩\n下一行".into())];
    assert_eq!(
        shortcut(&mut runtime, KeyCode::C).clipboard_commands,
        expected
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands,
        expected
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
            .clipboard_commands,
        expected
    );
    menu(&mut runtime, "edit");
    assert_eq!(menu(&mut runtime, "edit/copy").clipboard_commands, expected);
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(
        palette(&mut runtime, "edit/copy").clipboard_commands,
        expected
    );
    assert_eq!(runtime.focused(), Some(id));
    for command in [
        EditCommand::Cut,
        EditCommand::Paste,
        EditCommand::Undo,
        EditCommand::Redo,
        EditCommand::Delete,
    ] {
        assert!(
            runtime
                .dispatch_event(&UiEvent::Edit(command))
                .clipboard_commands
                .is_empty()
        );
    }
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_eq!(
        root(&mut runtime).read_state(|s| s.output_log.entries()[0].message.clone()),
        "原日志🧩\n下一行"
    );
}

#[test]
fn changing_nonempty_output_filter_cannot_retarget_original_selection() {
    let (mut runtime, rect) = text_fixture("Alpha 原日志");
    root(&mut runtime).with_state(|s| {
        s.output_log.push(EditorConsoleEntry::new(
            "Other",
            "Bravo 新日志",
            EditorConsoleLevel::Info,
        ));
        s.output_log_search.set_value("Alpha");
    });
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        760,
        crate::Theme::light(),
    ));
    select_all(&mut runtime, rect);
    assert_eq!(
        shortcut(&mut runtime, KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write("Engine\tAlpha 原日志".into())]
    );
    root(&mut runtime).with_state(|s| s.output_log_search.set_value("Bravo"));
    assert!(
        shortcut(&mut runtime, KeyCode::C)
            .clipboard_commands
            .is_empty(),
        "不能把旧行号投向另一组非空筛选结果"
    );
    shortcut(&mut runtime, KeyCode::A);
    assert_eq!(
        shortcut(&mut runtime, KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write("Other\tBravo 新日志".into())]
    );
}

#[test]
fn hidden_output_target_cannot_replay_palette_copy_into_visible_input() {
    let (mut runtime, rect) = text_fixture("原日志");
    select_all(&mut runtime, rect);
    let mut event = KeyboardEvent::new(KeyCode::P, KeyboardEventType::Down);
    event.ctrl = true;
    event.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("edit/copy")));
    assert!(root(&mut runtime).activate_panel_tab("console"));
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .clipboard_commands
            .is_empty()
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
