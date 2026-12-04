//! 原设置页真实Move建立提示，Leave/失焦由原Runtime撤回；不注入hover或焦点。
use super::*;

fn frame(runtime: &mut UiRuntime, button: Rect) -> (usize, usize) {
    let mut ctx = UIRenderContext::new_headless(920, 720, Theme::light());
    runtime.render(&mut ctx);
    let mut popover = ctx.theme.colors.bg_popover;
    popover[3] = 1.;
    let fills = ctx.shape_renderer.debug_fill_rects();
    (
        fills
            .iter()
            .filter(|fill| fill.rect == button && fill.color == ctx.theme.colors.component_hover)
            .count(),
        fills.iter().filter(|fill| fill.color == popover).count(),
    )
}

fn assert_navigation_hover_is_cancelled(event: UiEvent, loses_focus: bool) {
    for key in ["json", "reload"] {
        let mut runtime = runtime();
        let id = json_input(&mut runtime);
        let draft = r#"{"appearance.name":"提示保留草稿","future.plugin":{"keep":true}}"#;
        for edit in [
            UiEvent::Edit(EditCommand::SelectAll),
            UiEvent::Text(TextEvent::new(draft)),
        ] {
            assert!(runtime.dispatch_event(&edit).application_actions.is_empty());
        }
        assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), false));
        let original = root(&mut runtime).current_model();
        let local = if key == "json" {
            super::super::settings_chrome::json_button(920.)
        } else {
            super::super::settings_chrome::reload_button(920.)
        };
        let button = root(&mut runtime).transform.local_rect_to_world(local);
        let baseline = frame(&mut runtime, button);
        assert_eq!(root(&mut runtime).chrome.hovered, None);
        assert_eq!(baseline.0, 0);
        let moved = runtime.dispatch_event(&UiEvent::pointer_move(center(button)));
        assert!(moved.application_actions.is_empty());
        assert_eq!(runtime.focused(), Some(id));
        assert_eq!(root(&mut runtime).chrome.hovered, Some(key));
        let visible = frame(&mut runtime, button);
        assert_eq!(visible.0, 1, "须先真实绘制导航hover背景");
        assert_eq!(visible.1, baseline.1 + 1, "须先真实绘制原Tooltip正文");

        let cancelled = runtime.dispatch_event(&event);
        assert!(cancelled.application_actions.is_empty());
        // 立即render，不用额外synchronize/Move掩盖取消遗漏。
        let after = frame(&mut runtime, button);
        let owner = root(&mut runtime).chrome.hovered;
        eprintln!(
            "SETTINGS_CHROME_CANCEL loses_focus={loses_focus} key={key} owner={owner:?} hovered_fills={} popovers={} baseline_popovers={} actual_focus={:?}",
            after.0,
            after.1,
            baseline.1,
            runtime.focused()
        );
        assert_eq!(owner, None, "原取消必须撤回设置页导航hover所有者");
        assert_eq!(after, baseline, "原取消后导航背景和提示正文均须消失");
        assert_eq!(
            runtime.focused(),
            if loses_focus { None } else { Some(id) },
            "Leave保原Input焦点，窗口失焦只沿原FocusManager清焦点"
        );
        assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), false));
        assert_eq!(root(&mut runtime).current_model(), original);
        if loses_focus {
            assert!(
                runtime
                    .dispatch_event(&UiEvent::Window(crate::WindowEvent::Focused))
                    .application_actions
                    .is_empty()
            );
        }
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_move(center(button)))
                .application_actions
                .is_empty()
        );
        assert_eq!(root(&mut runtime).chrome.hovered, Some(key));
        assert_eq!(
            frame(&mut runtime, button),
            visible,
            "真实新Move仍可重新悬停"
        );
        assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), false));
        assert_eq!(root(&mut runtime).current_model(), original);
    }
}

#[test]
fn settings_chrome_leave_clears_original_hover_and_tooltip_without_losing_draft() {
    assert_navigation_hover_is_cancelled(UiEvent::pointer_leave(), false);
}

#[test]
fn settings_chrome_window_unfocused_clears_original_hover_and_tooltip_without_applying() {
    assert_navigation_hover_is_cancelled(UiEvent::Window(crate::WindowEvent::Unfocused), true);
}
