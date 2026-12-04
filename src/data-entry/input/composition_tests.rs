//! 输入法事件→真实绘制光标→候选窗同帧几何，包含中文、软换行与取消。
use super::*;

fn input(kind: InputType, value: &str, width: f32, height: f32) -> Input {
    let mut input = Input::new(InputConfig {
        input_type: kind,
        value: value.into(),
        ..Default::default()
    })
    .size(width, height)
    .position(23.0, 17.0);
    input.update_transform(&Transform2D::identity());
    input.focused = true;
    input
}
fn ime(input: &mut Input, event: ImeEvent) -> crate::core::ImeCandidateArea {
    let mut runtime = crate::UiRuntime::new(std::mem::take(input));
    let outcome = runtime.dispatch_event(&UiEvent::Ime(event));
    *input = std::mem::take(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Input>()
            .unwrap(),
    );
    outcome.ime_candidate_area.expect("事件当次给出候选窗位置")
}
fn render(input: &mut Input) -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless(600, 300, Theme::light());
    Component::render(input, &mut ctx);
    ctx
}
fn same_area(input: &Input, ctx: &UIRenderContext, area: crate::core::ImeCandidateArea) {
    let rect = input.get_cursor_rect(ctx);
    assert!(
        (area.position.x - rect.x).abs() < 0.01,
        "候选窗横向不能落后一帧"
    );
    assert!(
        (area.position.y - rect.y).abs() < 0.01,
        "候选窗换行必须跟随光标"
    );
}

#[test]
fn single_and_multiline_pinyin_caret_follows_preedit_and_its_internal_cursor() {
    for kind in [InputType::Text, InputType::Textarea, InputType::Password] {
        let mut input = input(kind, "我们", 500.0, 80.0);
        render(&mut input);
        let base = input.cursor_world_rect.x;
        let area = ime(
            &mut input,
            ImeEvent::Preedit("dou'shi'gon".into(), Some(11)),
        );
        let ctx = render(&mut input);
        let end = input.get_cursor_rect(&ctx).x;
        assert!(end > base + 10.0, "光标必须跟随拼音末尾");
        same_area(&input, &ctx, area);
        assert_eq!(input.value(), "我们");
        let area = ime(&mut input, ImeEvent::Preedit("dou'shi'gon".into(), Some(4)));
        let ctx = render(&mut input);
        let internal = input.get_cursor_rect(&ctx).x;
        assert!(internal > base && internal < end, "尊重IME内部移动的位置");
        same_area(&input, &ctx, area);
        let area = ime(&mut input, ImeEvent::Commit("都是共".into()));
        let ctx = render(&mut input);
        same_area(&input, &ctx, area);
        assert_eq!(input.value(), "我们都是共");
        assert!(!input.has_ime_preedit());
        let area = ime(&mut input, ImeEvent::Preedit("quxiao".into(), Some(6)));
        let ctx = render(&mut input);
        same_area(&input, &ctx, area);
        let area = ime(&mut input, ImeEvent::Preedit(String::new(), None));
        let ctx = render(&mut input);
        same_area(&input, &ctx, area);
        assert_eq!(input.value(), "我们都是共");
    }
}

#[test]
fn multiline_long_preedit_wraps_and_reveals_caret_without_mutating_document() {
    let mut input = input(InputType::Textarea, "我们\n", 90.0, 44.0);
    let preedit = "dou'shi'gong'cheng'shi'pin'yin";
    let area = ime(
        &mut input,
        ImeEvent::Preedit(preedit.into(), Some(preedit.len())),
    );
    let ctx = render(&mut input);
    same_area(&input, &ctx, area);
    assert!(input.textarea.lines.len() > 3);
    assert!(input.textarea.scroll_y > 0.0);
    let rect = input.get_cursor_rect(&ctx);
    let view = input.textarea.viewport;
    assert!(rect.x >= 23.0 + view.x && rect.right() <= 23.0 + view.right());
    assert!(rect.y >= 17.0 + view.y && rect.bottom() <= 17.0 + view.bottom() + 0.01);
    assert_eq!(input.value(), "我们\n");
    let area = ime(&mut input, ImeEvent::Disabled);
    let ctx = render(&mut input);
    same_area(&input, &ctx, area);
    assert_eq!(input.textarea.lines.len(), 2);
    assert_eq!(input.textarea.scroll_y, 0.0);
}

#[test]
fn composing_in_middle_replaces_only_selection_and_preserves_suffix_and_cancel() {
    for kind in [InputType::Text, InputType::Textarea] {
        let mut input = input(kind, "甲乙丙丁", 500.0, 80.0);
        input.cursor_position = 3;
        input.selection_range = Some((1, 3));
        ime(&mut input, ImeEvent::Preedit("pinyin".into(), Some(6)));
        let display = input.text_display();
        assert_eq!(display.slice(0, display.len()), "甲pinyin丁");
        assert_eq!(display.caret, 7);
        assert_eq!(display.source_position(8), 4);
        assert_eq!(input.value(), "甲乙丙丁");
        ime(&mut input, ImeEvent::Preedit(String::new(), None));
        let display = input.text_display();
        assert_eq!(display.slice(0, display.len()), "甲乙丙丁");
        assert_eq!(input.selection_range, Some((1, 3)));
        ime(&mut input, ImeEvent::Preedit("pin".into(), Some(3)));
        ime(&mut input, ImeEvent::Commit("拼".into()));
        assert_eq!(input.value(), "甲拼丁");
    }
}

#[test]
fn platform_byte_cursor_never_splits_unicode_grapheme_and_none_hides_caret() {
    let text = "你e\u{301}👨‍👩‍👦";
    for (byte, expected) in [
        (0, 0),
        (2, 0),
        (3, 1),
        (4, 1),
        (5, 1),
        (6, 2),
        (7, 2),
        (text.len(), 3),
        (usize::MAX, 3),
    ] {
        assert_eq!(ime_cursor_grapheme_index(text, byte), expected);
    }
    for kind in [InputType::Text, InputType::Textarea] {
        let mut input = input(kind, "前", 500.0, 80.0);
        ime(&mut input, ImeEvent::Preedit(text.into(), Some(6)));
        assert_eq!(input.text_display().caret, 3);
        assert!(input.caret_is_visible());
        ime(&mut input, ImeEvent::Preedit(text.into(), None));
        assert!(!input.caret_is_visible(), "平台None要求隐藏组合光标");
        assert_eq!(input.text_display().caret, 4, "候选窗仍锚定完整预编辑末尾");
    }
}

#[test]
fn narrow_single_line_preedit_scrolls_candidate_and_caret_together() {
    let mut input = input(InputType::Text, "我们我们", 86.0, 26.0);
    let area = ime(
        &mut input,
        ImeEvent::Preedit("dou'shi'gong'cheng".into(), Some(17)),
    );
    let ctx = render(&mut input);
    same_area(&input, &ctx, area);
    let font = input.config.size.get_input_font_size();
    let view = input.text_viewport_with(86.0, 26.0, font, |s| ctx.measure_text(s, font));
    assert!(input.text_origin_x < view.x);
    assert!(input.cursor_world_rect.right() <= 23.0 + view.right() + 0.01);
    assert_eq!(input.value(), "我们我们");
}

#[test]
fn blur_removes_wrapped_preedit_from_layout_and_preserves_original_value() {
    let mut input = input(InputType::Textarea, "我们", 80.0, 44.0);
    ime(
        &mut input,
        ImeEvent::Preedit("chang'pin'yin'zu'he".into(), Some(18)),
    );
    render(&mut input);
    assert!(input.textarea.lines.len() > 1);
    let id = input.id().to_string();
    Component::handle_event(
        &mut input,
        &mut crate::core::EventCtx::default(),
        &UiEvent::Blur(crate::core::BlurEvent { target_id: id }),
    );
    render(&mut input);
    assert!(!input.caret_is_visible());
    assert_eq!(input.textarea.lines.len(), 1);
    assert_eq!(input.value(), "我们");
}
