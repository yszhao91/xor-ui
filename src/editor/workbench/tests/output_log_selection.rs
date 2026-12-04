//! 通过原工作台/Runtime 验证 Unicode 拖选、剪贴板命令、过滤和捕获，不使用替代组件。
use super::*;
use crate::core::{
    ClipboardCommand, ClipboardEvent, KeyboardEvent, KeyboardEventType, UiRuntime, WindowEvent,
};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(message: &str) -> (UiRuntime, Rect) {
    fixture_with_profile(message, EditorWorkbenchProfile::default())
}
fn fixture_with_profile(message: &str, profile: EditorWorkbenchProfile) -> (UiRuntime, Rect) {
    let mut workbench = EditorWorkbench::new_with_profile(1200.0, 760.0, profile);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("output_log"));
    workbench.with_state(|s| {
        s.output_log.clear();
        s.output_log.push(EditorConsoleEntry::new(
            "Engine",
            message,
            EditorConsoleLevel::Info,
        ));
    });
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(id, rect)| {
            (id == "output_log").then(|| EditorWorkbench::dock_content_rect(rect))
        })
        .unwrap();
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        760,
        crate::Theme::light(),
    ));
    (runtime, rect)
}

mod editing;
fn shortcut(runtime: &mut UiRuntime, key: KeyCode) -> crate::core::RuntimeOutcome {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event))
}
#[test]
fn output_log_drag_copies_unicode_across_rows_and_releases_capture() {
    let (mut runtime, rect) = fixture("A你e\u{301}👩‍💻BC\n下一行");
    let view = panels::output_log::row_viewport(rect);
    let x = view.bounds.x + 74.0;
    let fonts = crate::core::FontSystem::shared().unwrap();
    let width = fonts.shape_text("A", 11.0).width;
    let down = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        x + width,
        view.bounds.y + 10.0,
    )));
    assert!(down.pointer_capture.is_some());
    assert_eq!(down.focused, down.pointer_capture);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        view.bounds.right() + 60.0,
        view.bounds.y + 32.0,
    )));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(Point::new(x, view.bounds.y + 32.0)))
            .pointer_capture
            .is_none()
    );
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(x, view.bounds.y + 32.0)));
    let expected = "你e\u{301}👩‍💻BC\n下一行";
    for theme in [crate::Theme::light(), crate::Theme::dark()] {
        let mut render = UIRenderContext::new_headless(1200, 760, theme);
        render.scale_factor = 1.5;
        runtime.render(&mut render);
    }
    assert_eq!(
        runtime.focused(),
        down.focused,
        "拖选结束后必须保留文字焦点"
    );
    assert_eq!(
        root(&mut runtime).read_state(|s| s.output_log.selected_text(s.output_log_search.value())),
        Some(expected.into())
    );
    assert_eq!(
        shortcut(&mut runtime, KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write(expected.into())]
    );
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Copy))
            .clipboard_commands,
        vec![ClipboardCommand::Write(expected.into())]
    );
    root(&mut runtime).read_state(|s| {
        assert!(!s.output_log.follow_tail());
        assert!(!s.output_log.selection.dragging);
        assert_eq!(s.output_log.entries()[0].message, "A你e\u{301}👩‍💻BC\n下一行");
    });
    assert!(!root(&mut runtime).dock_layout.is_dragging_panel());
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
#[test]
fn output_log_select_all_includes_offscreen_filtered_rows_and_search_owns_its_keys() {
    let (mut runtime, rect) = fixture(
        &(0..80)
            .map(|i| format!("中文行{i}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let view = panels::output_log::row_viewport(rect);
    let point = Point::new(view.bounds.x + 75.0, view.bounds.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert!(root(&mut runtime).read_state(|s| s.output_log.selection.active));
    assert!(runtime.focused().is_some());
    shortcut(&mut runtime, KeyCode::A);
    let copied = shortcut(&mut runtime, KeyCode::C).clipboard_commands;
    let expected = format!(
        "Engine\t{}",
        (0..80)
            .map(|i| format!("中文行{i}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(copied, vec![ClipboardCommand::Write(expected)]);
    root(&mut runtime).with_state(|s| {
        s.output_log_search.set_value("不存在");
        s.output_log.reset_scroll();
    });
    assert!(
        shortcut(&mut runtime, KeyCode::C)
            .clipboard_commands
            .is_empty()
    );
    let search = panels::output_log::search_rect(rect);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        search.x + 5.0,
        search.y + 12.0,
    )));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(
        search.x + 5.0,
        search.y + 12.0,
    )));
    shortcut(&mut runtime, KeyCode::A);
    assert_eq!(
        shortcut(&mut runtime, KeyCode::C).clipboard_commands,
        vec![ClipboardCommand::Write("不存在".into())]
    );
}
#[test]
fn output_log_context_menu_uses_original_clipboard_and_unfocus_cancels_drag() {
    let (mut runtime, rect) = fixture("可复制的日志");
    let view = panels::output_log::row_viewport(rect);
    let point = Point::new(view.bounds.x + 75.0, view.bounds.y + 10.0);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    let result = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(result.pointer_capture.is_none());
    assert!(!root(&mut runtime).read_state(|s| s.output_log.selection.dragging));
    root(&mut runtime).set_host_managed_context_menu(true);
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        crate::PointerPhase::Click,
    ));
    let workbench = root(&mut runtime);
    assert!(workbench.context_menu.is_open());
    assert!(
        workbench
            .context_menu
            .items
            .iter()
            .any(|item| item.key == "output_log/select_all")
    );
    assert!(workbench.take_context_menu_request().is_none());
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        760,
        crate::Theme::light(),
    ));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        crate::PointerPhase::Click,
    ));
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        760,
        crate::Theme::light(),
    ));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .clipboard_commands,
        vec![ClipboardCommand::Write("Engine\t可复制的日志".into())]
    );
}

#[test]
fn output_log_tab_header_retains_original_panel_context_menu() {
    let (mut runtime, rect) = fixture("日志");
    root(&mut runtime).set_host_managed_context_menu(true);
    let point = Point::new(rect.x + 10.0, rect.y - 10.0);
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        crate::PointerPhase::Click,
    ));
    let workbench = root(&mut runtime);
    assert!(
        !workbench.context_menu.is_open(),
        "Dock 标签不能被正文复制菜单接管"
    );
    assert!(
        workbench.take_context_menu_request().is_some(),
        "仍交给原宿主生成面板停靠/关闭菜单"
    );
}
