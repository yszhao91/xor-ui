//! 原所有者的spacing职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn space_horizontal_gap_and_end_alignment_match_theory() {
    let mut layout = Space::new(200.0, 80.0)
        .direction(SpaceDirection::Horizontal)
        .size(Size::Small)
        .align(SpaceAlign::End)
        .add_child(fixed(40.0, 20.0))
        .add_child(fixed(30.0, 50.0));

    layout.layout_children();

    assert_rects_close(
        "space horizontal",
        &layout
            .get_child_positions()
            .into_iter()
            .zip([
                Rect::new(0.0, 0.0, 40.0, 20.0),
                Rect::new(0.0, 0.0, 30.0, 50.0),
            ])
            .map(|((x, y), mut rect)| {
                rect.x = x;
                rect.y = y;
                rect
            })
            .collect::<Vec<_>>(),
        &[
            Rect::new(0.0, 30.0, 40.0, 20.0),
            Rect::new(48.0, 0.0, 30.0, 50.0),
        ],
    );
    assert_rendered_rects_close(
        "space horizontal final render",
        &mut layout,
        200,
        80,
        &[
            Rect::new(0.0, 30.0, 40.0, 20.0),
            Rect::new(48.0, 0.0, 30.0, 50.0),
        ],
    );
}

#[test]
pub(super) fn grid_wraps_rows_by_span_and_uses_measured_row_height() {
    let mut layout = Grid::new(120.0, 200.0)
        .columns(4)
        .column_gap(4.0)
        .row_gap(10.0)
        .add_child(fixed(10.0, 20.0), 2)
        .add_child(fixed(10.0, 30.0), 1)
        .add_child(fixed(10.0, 40.0), 2)
        .add_child(fixed(10.0, 25.0), 2);

    layout.layout_children();

    assert_rects_close(
        "grid wrap",
        &layout.get_child_rects(),
        &[
            Rect::new(0.0, 0.0, 10.0, 20.0),
            Rect::new(62.0, 0.0, 10.0, 30.0),
            Rect::new(0.0, 40.0, 10.0, 40.0),
            Rect::new(62.0, 40.0, 10.0, 25.0),
        ],
    );
    assert_rendered_rects_close(
        "grid wrap final render",
        &mut layout,
        120,
        200,
        &[
            Rect::new(0.0, 0.0, 10.0, 20.0),
            Rect::new(62.0, 0.0, 10.0, 30.0),
            Rect::new(0.0, 40.0, 10.0, 40.0),
            Rect::new(62.0, 40.0, 10.0, 25.0),
        ],
    );
}

#[test]
pub(super) fn space_vertical_gap_and_center_alignment_match_theory() {
    let mut layout = Space::new(120.0, 200.0)
        .direction(SpaceDirection::Vertical)
        .size(Size::Small)
        .align(SpaceAlign::Center)
        .add_child(fixed(40.0, 20.0))
        .add_child(fixed(80.0, 30.0));

    layout.layout_children();

    let actual = layout
        .get_child_positions()
        .into_iter()
        .zip([
            Rect::new(0.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 0.0, 80.0, 30.0),
        ])
        .map(|((x, y), mut rect)| {
            rect.x = x;
            rect.y = y;
            rect
        })
        .collect::<Vec<_>>();

    assert_rects_close(
        "space vertical",
        &actual,
        &[
            Rect::new(20.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 28.0, 80.0, 30.0),
        ],
    );
    assert_rendered_rects_close(
        "space vertical final render",
        &mut layout,
        120,
        200,
        &[
            Rect::new(20.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 28.0, 80.0, 30.0),
        ],
    );
}

#[test]
pub(super) fn affix_top_and_bottom_offsets_match_theory() {
    let mut top = Affix::new(120.0, 100.0)
        .offset_top(12.0)
        .child(fixed(40.0, 20.0));
    top.layout_child();

    let mut bottom = Affix::new(120.0, 100.0)
        .offset_bottom(15.0)
        .child(fixed(40.0, 20.0));
    bottom.layout_child();

    assert_rects_close(
        "affix top",
        &[top.get_child_rect().expect("top child")],
        &[Rect::new(0.0, 12.0, 40.0, 20.0)],
    );
    assert_rects_close(
        "affix bottom",
        &[bottom.get_child_rect().expect("bottom child")],
        &[Rect::new(0.0, 65.0, 40.0, 20.0)],
    );
}

#[test]
pub(super) fn grid_and_affix_forward_events_to_their_children() {
    let grid_hits = Rc::new(Cell::new(0));
    let mut grid = Grid::new(120.0, 80.0)
        .columns(2)
        .add_child(Box::new(EventProbe::new(40.0, 20.0, grid_hits.clone())), 1);
    grid.transform_mut()
        .update_world_transform(&Transform2D::identity());

    let grid_result = Component::handle_event(
        &mut grid,
        &mut xor_ui::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(10.0, 10.0)),
    );

    assert_eq!(grid_result, EventPropagation::Stop);
    assert_eq!(grid_hits.get(), 1);

    let affix_hits = Rc::new(Cell::new(0));
    let mut affix = Affix::new(120.0, 80.0)
        .offset_top(12.0)
        .child(Box::new(EventProbe::new(40.0, 20.0, affix_hits.clone())));
    affix
        .transform_mut()
        .update_world_transform(&Transform2D::identity());

    let affix_result = Component::handle_event(
        &mut affix,
        &mut xor_ui::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(10.0, 20.0)),
    );

    assert_eq!(affix_result, EventPropagation::Stop);
    assert_eq!(affix_hits.get(), 1);
}
