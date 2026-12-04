use super::*;
use crate::core::component::Component;
use crate::core::interaction::{ImeEvent, KeyboardEvent, KeyboardEventType};
use crate::core::transform::Transform2D;

#[test]
fn input_component_handle_event_is_the_single_full_event_path() {
    let mut input = Input::new(InputConfig::new().max_length(8));
    input.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(12.0, 16.0))
        ),
        EventPropagation::Stop
    );
    assert!(input.focused);

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Ime(ImeEvent::Preedit("ni".into(), Some(2)))
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.ime_state.preedit.as_deref(), Some("ni"));

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Ime(ImeEvent::Commit("你".into()))
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.value(), "你");
    assert_eq!(input.cursor_position, 1);
    assert!(input.ime_state.preedit.is_none());

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Keyboard(KeyboardEvent {
                key: KeyCode::Backspace,
                event_type: KeyboardEventType::Down,
                ctrl: false,
                shift: false,
                alt: false,
                meta: false,
                repeat: false,
            }),
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.value(), "");
}

#[test]
fn printable_text_is_not_inserted_by_key_down() {
    let mut input = Input::new(InputConfig::new());
    input.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(8.0, 12.0)),
        ),
        EventPropagation::Stop
    );
    assert!(input.focused);
    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::A),
        ),
        EventPropagation::Continue
    );
    assert_eq!(input.value(), "");
    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Text(crate::core::TextEvent::new("a")),
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.value(), "a");
}

#[test]
fn input_public_render_delegates_to_component_path() {
    let mut ctx = UIRenderContext::new_headless(240, 80, crate::core::Theme::light());
    let mut input = Input::new(InputConfig::new().value("asset")).position(24.0, 18.0);

    input.render(&mut ctx);

    assert!(
        !ctx.shape_renderer.vertices.is_empty(),
        "public render should draw through the unified component path"
    );
}

#[test]
fn input_wrappers_are_components_and_share_input_event_semantics() {
    let mut password = InputPassword::new();
    password.update_transform(&Transform2D::identity());
    assert_eq!(
        Component::handle_event(
            &mut password,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(8.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut password,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Text(crate::core::TextEvent::new("b"))
        ),
        EventPropagation::Stop
    );
    assert_eq!(password.input.value(), "b");

    let mut search = InputSearch::new();
    search.update_transform(&Transform2D::identity());
    assert_eq!(
        Component::handle_event(
            &mut search,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(8.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut search,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Ime(ImeEvent::Commit("asset".into()))
        ),
        EventPropagation::Stop
    );
    assert_eq!(search.input.value(), "asset");

    let mut number = InputNumber::new();
    number.update_transform(&Transform2D::identity());
    assert_eq!(
        Component::handle_event(
            &mut number,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(8.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut number,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Text(crate::core::TextEvent::new("3"))
        ),
        EventPropagation::Stop
    );
    assert_eq!(number.input.value(), "3");
}

#[test]
fn number_programmatic_value_keeps_edit_buffer_in_sync() {
    let mut number = InputNumber::with_value(80.0);
    number.input.focused = true;
    number.input.select_all();
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(number.input.selected_text().as_deref(), Some("80"));
    assert_eq!(
        Component::handle_event(
            &mut number,
            &mut ctx,
            &UiEvent::Text(crate::core::TextEvent::new("50")),
        ),
        EventPropagation::Stop
    );
    assert_eq!(number.input.value(), "50");
    assert_eq!(number.input.cursor_position, 2);
}

#[test]
fn input_group_dispatches_events_through_component_children() {
    let mut group = InputGroup::new();
    group.add_input(Input::new(InputConfig::new()).position(0.0, 0.0));
    group.add_input(Input::new(InputConfig::new()).position(220.0, 0.0));
    group.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut group,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(232.0, 12.0))
        ),
        EventPropagation::Stop
    );
    assert!(group.inputs[1].focused);
    assert!(!group.inputs[0].focused);
}

#[test]
fn pointer_positions_cursor_and_drag_selects_by_shaped_text_metrics() {
    let mut input = Input::new(InputConfig::new().value("A你BC")).size(260.0, 32.0);
    input.update_transform(&Transform2D::identity());
    let mut render = UIRenderContext::new_headless(280, 64, crate::core::Theme::light());
    Component::render(&mut input, &mut render);

    let start = input.text_origin_x + input.grapheme_offsets[1] + 0.1;
    let end = input.text_origin_x + input.grapheme_offsets[3] - 0.1;
    let mut ctx = crate::core::EventCtx::default();
    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut ctx,
            &UiEvent::pointer_down(Point::new(start, 16.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.cursor_position, 1);
    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut ctx,
            &UiEvent::pointer_move(Point::new(end, 16.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.selection(), Some((1, 3)));
    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut ctx,
            &UiEvent::pointer_up(Point::new(end, 16.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(input.selected_text().as_deref(), Some("你B"));
    assert!(input.pointer_selection_anchor.is_none());
}

#[test]
fn ime_cursor_byte_offset_is_converted_to_grapheme_index() {
    assert_eq!(ime_cursor_grapheme_index("你a", 3), 1);
    assert_eq!(ime_cursor_grapheme_index("你a", 4), 2);
    assert_eq!(ime_cursor_grapheme_index("e\u{301}", 3), 1);
}

#[test]
fn clear_button_uses_rendered_geometry_and_does_not_reposition_caret() {
    let mut input = Input::new(
        InputConfig::new()
            .value("asset")
            .allow_clear(true)
            .show_count(true)
            .max_length(16),
    )
    .size(260.0, 32.0);
    input.update_transform(&Transform2D::translate(40.0, 20.0));
    let clear = input.clear_button_rect().expect("clear button");
    let point = Point::new(
        40.0 + clear.x + clear.width / 2.0,
        20.0 + clear.y + clear.height / 2.0,
    );
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(
        Component::handle_event(&mut input, &mut ctx, &UiEvent::pointer_down(point)),
        EventPropagation::Stop
    );
    assert_eq!(input.cursor_position, 5);
    assert_eq!(
        Component::handle_event(&mut input, &mut ctx, &UiEvent::pointer_click(point)),
        EventPropagation::Stop
    );
    assert_eq!(input.value(), "");
    assert_eq!(input.cursor_position, 0);
}
