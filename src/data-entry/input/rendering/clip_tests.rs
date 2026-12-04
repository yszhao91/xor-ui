//! 输入框真实渲染、可见光标和点击测量共用的边界合同。
use super::*;
use crate::core::component::Component;
use crate::core::renderer::GlyphInfo;
use crate::core::transform::Transform2D;

fn context() -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless(300, 100, Theme::light());
    for ch in "ABC你前缀后中文占位文字组合".chars() {
        ctx.text_renderer.insert_test_glyph(
            ch,
            GlyphInfo {
                uv: [0.0, 0.0, 0.1, 0.1],
                offset_x: 0.0,
                offset_y: 0.0,
                width: 9.0,
                height: 16.0,
                is_color: false,
            },
        );
    }
    ctx
}
#[test]
fn input_long_value_and_ime_stay_in_viewport_and_caret_hit_uses_scrolled_origin() {
    let mut input = Input::new(InputConfig::new().value("ABC你ABC你ABC你ABC你ABC你"))
        .size(86.0, 24.0)
        .position(25.0, 13.0);
    input.update_transform(&Transform2D::identity());
    input.focused = true;
    // 此例从末尾插入；有选区的IME替换另由composition_tests验收。
    input.ime_state.preedit = Some("组合ABC".to_string());
    input.ime_state.cursor = Some(4);
    let mut ctx = context();
    Component::render(&mut input, &mut ctx);
    let font = input.config.size.get_input_font_size();
    let viewport = input.text_viewport(&ctx, 86.0, 24.0, font);
    assert!(input.text_origin_x < viewport.x);
    assert!(!ctx.text_renderer.data.vertices.is_empty());
    for vertex in &ctx.text_renderer.data.vertices {
        let [x, y] = vertex.position;
        assert!(x >= 25.0 + viewport.x - 0.001 && x <= 25.0 + viewport.right() + 0.001);
        assert!(y >= 13.0 + viewport.y - 0.001 && y <= 13.0 + viewport.bottom() + 0.001);
    }
    assert!(input.cursor_world_rect.right() <= 25.0 + viewport.right() + 0.001);
    let expected = input.get_cursor_rect(&ctx);
    assert!((expected.x - input.cursor_world_rect.x).abs() < 0.001);
    let target = input.text_origin_x + input.grapheme_offsets[1];
    assert_eq!(input.cursor_index_at(target), 1);
    assert!(ctx.current_clip().is_none());
}
#[test]
fn input_placeholder_and_long_affixes_respect_control_boundary() {
    let mut input = Input::new(
        InputConfig::new()
            .placeholder("中文占位文字ABCABCABCABCABCABC")
            .prefix("前缀")
            .suffix("后缀"),
    )
    .size(96.0, 22.0)
    .position(20.0, 11.0);
    input.update_transform(&Transform2D::identity());
    let mut ctx = context();
    Component::render(&mut input, &mut ctx);
    assert!(!ctx.text_renderer.data.vertices.is_empty());
    for vertex in &ctx.text_renderer.data.vertices {
        let [x, y] = vertex.position;
        assert!((20.0..=116.0).contains(&x));
        assert!((11.0..=33.0).contains(&y));
    }
}

#[test]
fn focused_single_and_multiline_inputs_never_draw_placeholder_over_ime_preedit() {
    for kind in [InputType::Text, InputType::Textarea] {
        let mut input = Input::new(InputConfig::new().placeholder("ABCABC")).size(180.0, 64.0);
        input.config.input_type = kind;
        input.update_transform(&Transform2D::identity());
        let mut idle = context();
        Component::render(&mut input, &mut idle);
        assert!(!idle.text_renderer.data.vertices.is_empty());
        input.focused = true;
        let mut focused = context();
        Component::render(&mut input, &mut focused);
        assert!(
            focused.text_renderer.data.vertices.is_empty(),
            "聚焦空输入只显示插入点"
        );
        input.ime_state.preedit = Some("A".into());
        input.textarea.invalidate();
        let mut composing = context();
        Component::render(&mut input, &mut composing);
        let count = composing.text_renderer.data.vertices.len();
        assert!(
            count > 0 && count < idle.text_renderer.data.vertices.len(),
            "只绘制预编辑文本，不叠画占位文字"
        );
        input.focused = false;
        input.ime_state = Default::default();
        assert!(input.placeholder_is_visible());
    }
}
