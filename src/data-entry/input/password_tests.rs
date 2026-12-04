//! 密码绘制测量与复制隔离；使用假密钥。
use super::*;
#[test]
fn password_display_and_pointer_metrics_use_masked_graphemes() {
    let mut input = Input::new(InputConfig {
        input_type: InputType::Password,
        value: "密🔑x".into(),
        ..Default::default()
    });
    assert_eq!(input.display_slice(0, input.text_graphemes.len()), "***");
    input.cache_text_metrics_with(0., |text| {
        assert!(text.chars().all(|char| char == '*'));
        text.len() as f32
    });
    assert_eq!(input.grapheme_offsets, vec![0., 1., 2., 3.]);
    assert_eq!(input.value(), "密🔑x");
}

#[test]
fn password_copy_and_cut_never_write_system_clipboard() {
    let mut input = Input::new(InputConfig {
        input_type: InputType::Password,
        value: "fake-copy-key".into(),
        ..Default::default()
    });
    input.focused = true;
    input.select_all();
    let mut runtime = crate::UiRuntime::new(input);
    for event in [ClipboardEvent::Copy, ClipboardEvent::Cut] {
        let outcome = runtime.dispatch_event(&UiEvent::Clipboard(event));
        assert!(outcome.clipboard_commands.is_empty());
    }
    let input = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Input>()
        .unwrap();
    assert_eq!(input.value(), "fake-copy-key");
}

#[test]
fn password_wrapper_reveal_keeps_original_graphemes_selection_and_copy_isolation() {
    let mut password = InputPassword::new();
    password.input.set_value("密👨‍👩‍👧‍👦e\u{301}");
    password.input.focused = true;
    password.input.select_all();
    let selection = password.input.selection_range;
    let cursor = password.input.cursor_position;
    let mut ctx = UIRenderContext::new_headless(400, 100, Theme::light());
    Component::render(&mut password, &mut ctx);
    assert_eq!(password.input.display_slice(0, cursor), "***");
    assert_eq!(password.input.text_graphemes.len(), 3);
    assert_eq!(password.input.selection_range, selection);
    password.toggle_visibility();
    Component::render(&mut password, &mut ctx);
    assert_eq!(password.input.display_slice(0, cursor), "密👨‍👩‍👧‍👦e\u{301}");
    assert_eq!(password.input.config.input_type, InputType::Password);
    assert_eq!(password.input.cursor_position, cursor);
    assert_eq!(password.input.selection_range, selection);
    let mut runtime = crate::UiRuntime::new(password);
    for event in [ClipboardEvent::Copy, ClipboardEvent::Cut] {
        assert!(
            runtime
                .dispatch_event(&UiEvent::Clipboard(event))
                .clipboard_commands
                .is_empty()
        );
    }
    let password = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<InputPassword>()
        .unwrap();
    assert!(!password.input.can_undo_text());
    password.toggle_visibility();
    Component::render(password, &mut ctx);
    assert_eq!(password.input.display_slice(0, cursor), "***");
    assert_eq!(password.input.value(), "密👨‍👩‍👧‍👦e\u{301}");
}

#[test]
fn password_reveal_metrics_and_ime_caret_share_display_without_changing_type() {
    let mut input = Input::new(InputConfig {
        input_type: InputType::Password,
        value: "secret".into(),
        ..Default::default()
    });
    input.focused = true;
    input.ime_state.preedit = Some("组合".into());
    input.ime_state.cursor = Some(1);
    let ctx = UIRenderContext::new_headless(300, 100, Theme::light());
    for visible in [false, true, false] {
        input.set_password_visible(visible);
        let text = if visible { "secret" } else { "******" };
        let composition = if visible { "组" } else { "*" };
        let font = input.config.size.get_input_font_size();
        input.cache_text_metrics(&ctx, 12.0, font);
        assert_eq!(
            *input.grapheme_offsets.last().unwrap(),
            ctx.measure_text(text, font)
        );
        assert_eq!(
            input.get_cursor_rect(&ctx).x,
            input.text_padding_x().0
                + ctx.measure_text(text, font)
                + ctx.measure_text(composition, font)
        );
        assert_eq!(input.config.input_type, InputType::Password);
    }
}
