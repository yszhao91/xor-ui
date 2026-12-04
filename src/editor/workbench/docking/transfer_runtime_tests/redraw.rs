//! 原API单项Before：原hover撤销必须通过本次Outcome通知按需绘制宿主。
use super::*;

fn action_hover(runtime: &mut UiRuntime, key: &str) -> Option<String> {
    wb(runtime).read_state(|state| {
        let transcript = if key == "ai_assistant" {
            &state.ai_transcript
        } else {
            &state.chat_editors[key].transcript
        };
        transcript
            .workbench
            .hovered_action
            .as_deref()
            .map(str::to_owned)
    })
}

fn hover_settings_without_focus(runtime: &mut UiRuntime, key: &str) {
    assert!(wb(runtime).show_panel_raw(key));
    render(runtime);
    let (_, bounds) = wb(runtime)
        .dock_layout
        .get_active_tab_rects()
        .into_iter()
        .find(|(id, _)| id == key)
        .expect("原Chat实际可见Tab");
    let settings = panels::ai::geometry::settings_rect(EditorWorkbench::dock_content_rect(bounds));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        settings.x + settings.width / 2.,
        settings.y + settings.height / 2.,
    )));
    assert_eq!(action_hover(runtime, key).as_deref(), Some("settings"));
}

fn quiescent(runtime: &mut UiRuntime) {
    assert_eq!(runtime.focused(), None, "资格：没有Focus可顺带触发重绘");
    assert_eq!(runtime.pointer_capture(), None, "资格：没有捕获或拖动");
    assert!(
        runtime.overlays().is_empty(),
        "资格：没有overlay可顺带触发重绘"
    );
    wb(runtime).read_state(|state| {
        let no_gesture = |transcript: &state::ai::AiTranscriptViewState,
                          composer: &state::ai::AiComposerViewState| {
            transcript.drag.is_none()
                && !transcript
                    .selection
                    .as_ref()
                    .is_some_and(|selection| selection.dragging)
                && composer.drag.is_none()
                && !transcript.workbench.session_select.is_open
                && !transcript.workbench.agent_select.is_open
        };
        assert!(no_gesture(&state.ai_transcript, &state.ai_composer));
        assert!(!state.ai_input.focused && !state.ai_input.has_ime_preedit());
        for view in state.chat_editors.values() {
            assert!(no_gesture(&view.transcript, &view.composer));
            assert!(!view.input.focused && !view.input.has_ime_preedit());
        }
    });
}

#[test]
fn ai_owner_redraw_runtime_unfocus_hover_only_requests_original_frame() {
    // 同一项覆盖默认助手和中央Chat，分别命中close_ai_controls及host::cancel原叶。
    for key in ["ai_assistant", "chat:one"] {
        let mut source = fixture();
        source.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
        hover_settings_without_focus(&mut source, key);
        render(&mut source); // 原UiRuntime::render清空上一帧dirty，不能借前次Move通过。
        quiescent(&mut source);
        let author = snapshot(&mut source, key);
        let idle = source.synchronize();
        assert!(!idle.redraw_requested, "资格：原render后没有其它待重绘工作");
        assert_eq!(action_hover(&mut source, key).as_deref(), Some("settings"));
        let outcome = source.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
        assert_eq!(
            action_hover(&mut source, key),
            None,
            "本次Unfocused清理原hover"
        );
        assert_eq!(
            snapshot(&mut source, key),
            author,
            "清理不能换作者或改草稿/正文选文"
        );
        quiescent(&mut source);
        assert!(
            outcome.redraw_requested,
            "原hover撤销必须通过本次DispatchOutcome请求新帧：{key}"
        );
        assert!(outcome.application_actions.is_empty());
        assert!(outcome.clipboard_commands.is_empty());
    }
}
