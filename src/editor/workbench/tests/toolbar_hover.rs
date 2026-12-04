//! 原UiRuntime真实菜单/Escape路径，验证提示和按钮背景不会残留在其他面板。
use super::{fixture::*, *};

fn workbench(runtime: &mut crate::UiRuntime) -> &mut EditorWorkbench {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap()
}

#[test]
fn toolbar_hover_clears_intrinsic_state_before_menu_and_after_escape() {
    for escape in [false, true] {
        let mut editor = reference_menu_workbench(980.0, 640.0);
        editor.update_transform(&Transform2D::identity());
        editor.layout();
        editor.synchronize_toolbar_model();
        let rotate = editor.toolbar_item_rect("rotate").unwrap();
        let menu = editor.menu.command_rect("file").unwrap();
        let mut runtime = crate::UiRuntime::new(editor);
        let mut ctx = UIRenderContext::new_headless(980, 640, crate::Theme::light());
        runtime.render(&mut ctx);
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
            rotate.x + 8.0,
            rotate.y + 8.0,
        )));
        assert_eq!(
            workbench(&mut runtime).toolbar.hovered_key(),
            Some("rotate")
        );
        assert_eq!(
            workbench(&mut runtime)
                .state_snapshot()
                .hovered_toolbar_key
                .as_deref(),
            Some("rotate")
        );
        if escape {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        } else {
            let point = Point::new(menu.x + menu.width / 2.0, menu.y + menu.height / 2.0);
            runtime.dispatch_event(&UiEvent::pointer_move(point));
            runtime.dispatch_event(&UiEvent::pointer_click(point));
            assert!(workbench(&mut runtime).menu.current_open_key().is_some());
        }
        runtime.render(&mut ctx);
        let editor = workbench(&mut runtime);
        assert_eq!(
            editor.toolbar.hovered_key(),
            None,
            "escape={escape}, projection={:?}",
            editor.state_snapshot().hovered_toolbar_key
        );
        assert_eq!(editor.state_snapshot().hovered_toolbar_key, None);
    }
}

#[test]
fn toolbar_overflow_hover_preserves_original_tooltip_and_opens_palette_in_real_runtime() {
    for width in [1600_u32, 720] {
        let profile = EditorWorkbenchProfile {
            grouped_toolbar: true,
            toolbar_overflow_always_visible: true,
            toolbar_overflow_label: "更多",
            toolbar_overflow_tooltip: "显示更多命令",
            menu_factory: Some(|| {
                vec![
                    MenuItem::new("file", "File")
                        .children(vec![MenuItem::new("open_document", "打开文件")]),
                ]
            }),
            ..Default::default()
        };
        let mut editor = EditorWorkbench::new_with_profile(width as f32, 640., profile);
        editor.update_transform(&Transform2D::identity());
        editor.layout();
        let mut runtime = crate::UiRuntime::new(editor);
        let mut ctx = UIRenderContext::new_headless(width, 640, crate::Theme::light());
        runtime.render(&mut ctx);
        let rect = workbench(&mut runtime)
            .toolbar_item_rect("toolbar/overflow")
            .expect("原响应式模型必须生成overflow");
        assert!(
            rect.x >= 0. && rect.y >= 0. && rect.right() <= width as f32 && rect.bottom() <= 640.
        );
        let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        runtime.synchronize();
        let editor = workbench(&mut runtime);
        assert_eq!(
            editor.toolbar.hovered_key(),
            Some("toolbar/overflow"),
            "原Runtime末端reconcile不能清除合法overflow hover"
        );
        assert_eq!(
            editor.state_snapshot().hovered_toolbar_key.as_deref(),
            Some("toolbar/overflow")
        );
        assert_eq!(
            editor
                .toolbar
                .items
                .iter()
                .find(|i| i.key == "toolbar/overflow")
                .unwrap()
                .tooltip_text(),
            "显示更多命令"
        );
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        runtime.dispatch_event(&UiEvent::pointer_up(point));
        assert!(
            workbench(&mut runtime).command_palette.is_open(),
            "原Up已打开命令面板"
        );
        // 跨真实render/synchronize也不能让同一手势尾Click关闭新弹层。
        runtime.synchronize();
        runtime.render(&mut ctx);
        runtime.dispatch_event(&UiEvent::pointer_up(point));
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        assert!(workbench(&mut runtime).command_palette.is_open());
        assert!(
            !workbench(&mut runtime).has_host_commands(),
            "仅打开原面板不能执行所列命令"
        );
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        assert!(!workbench(&mut runtime).command_palette.is_open());
        assert!(
            workbench(&mut runtime)
                .state_snapshot()
                .hovered_toolbar_key
                .is_none()
        );
        assert!(workbench(&mut runtime).toolbar.hovered_key().is_none());
    }
}

#[test]
fn overflow_release_tail_does_not_close_palette_and_fresh_palette_down_invokes_once() {
    for frame_between in [false, true] {
        let profile = EditorWorkbenchProfile {
            grouped_toolbar: true,
            toolbar_overflow_always_visible: true,
            menu_factory: Some(|| {
                vec![
                    MenuItem::new("fixture", "Fixture")
                        .children(vec![MenuItem::new("fixture/action", "执行夹具命令")]),
                ]
            }),
            ..Default::default()
        };
        let mut editor = EditorWorkbench::new_with_profile(980., 640., profile);
        editor.update_transform(&Transform2D::identity());
        editor.layout();
        let mut runtime = crate::UiRuntime::new(editor);
        let mut ctx = UIRenderContext::new_headless(980, 640, crate::Theme::dark());
        runtime.render(&mut ctx);
        let rect = workbench(&mut runtime)
            .toolbar_item_rect("toolbar/overflow")
            .unwrap();
        let trigger = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        runtime.dispatch_event(&UiEvent::pointer_down(trigger));
        runtime.dispatch_event(&UiEvent::pointer_up(trigger));
        assert!(workbench(&mut runtime).command_palette.is_open());
        if frame_between {
            runtime.synchronize();
            runtime.render(&mut ctx);
        }
        runtime.dispatch_event(&UiEvent::pointer_click(trigger));
        assert!(
            workbench(&mut runtime).command_palette.is_open(),
            "同手势Click不能关闭原Up新开模态"
        );
        assert!(workbench(&mut runtime).take_host_commands().is_empty());
        let palette = &workbench(&mut runtime).command_palette;
        // 第一真实结果行；新Down归当前Overlay，不能被旧Toolbar完成字段永久吞掉。
        let result = palette
            .transform
            .local_rect_to_world(Rect::new(12., 48., 20., 16.));
        let point = Point::new(
            result.x + result.width * 0.5,
            result.y + result.height * 0.5,
        );
        for e in [
            UiEvent::pointer_down(point),
            UiEvent::pointer_up(point),
            UiEvent::pointer_click(point),
        ] {
            runtime.dispatch_event(&e);
        }
        assert!(!workbench(&mut runtime).command_palette.is_open());
        let commands = workbench(&mut runtime).take_host_commands();
        assert_eq!(commands.len(), 1, "新手势执行原命令恰一次");
        assert_eq!(commands[0].key, "fixture/action");
    }
}
