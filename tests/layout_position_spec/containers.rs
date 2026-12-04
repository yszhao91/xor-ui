//! 原所有者的containers职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn container_vertical_padding_spacing_and_end_alignment_match_theory() {
    let mut layout = Container::new(200.0, 160.0)
        .with_padding(Padding::new(10.0, 20.0, 30.0, 40.0))
        .with_direction(LayoutDirection::Vertical)
        .with_spacing(6.0)
        .with_alignment(Alignment::End);

    layout.add_child(fixed(50.0, 20.0));
    layout.add_child(fixed(70.0, 30.0));

    layout.layout_children();

    assert_rects_close(
        "container vertical",
        &layout.get_child_rects(),
        &[
            Rect::new(130.0, 10.0, 50.0, 20.0),
            Rect::new(110.0, 36.0, 70.0, 30.0),
        ],
    );
    assert_rendered_rects_close(
        "container vertical final render",
        &mut layout,
        200,
        160,
        &[
            Rect::new(130.0, 10.0, 50.0, 20.0),
            Rect::new(110.0, 36.0, 70.0, 30.0),
        ],
    );
}

#[test]
pub(super) fn container_horizontal_padding_spacing_and_center_alignment_match_theory() {
    let mut layout = Container::new(220.0, 120.0)
        .with_padding(Padding::new(10.0, 20.0, 30.0, 40.0))
        .with_direction(LayoutDirection::Horizontal)
        .with_spacing(8.0)
        .with_alignment(Alignment::Center);

    layout.add_child(fixed(50.0, 20.0));
    layout.add_child(fixed(70.0, 40.0));

    layout.layout_children();

    assert_rects_close(
        "container horizontal",
        &layout.get_child_rects(),
        &[
            Rect::new(40.0, 40.0, 50.0, 20.0),
            Rect::new(98.0, 30.0, 70.0, 40.0),
        ],
    );
    assert_rendered_rects_close(
        "container horizontal final render",
        &mut layout,
        220,
        120,
        &[
            Rect::new(40.0, 40.0, 50.0, 20.0),
            Rect::new(98.0, 30.0, 70.0, 40.0),
        ],
    );
}

#[test]
pub(super) fn nested_container_final_render_world_positions_match_theory() {
    let mut root = Container::new(400.0, 300.0)
        .with_padding(Padding::new(10.0, 20.0, 0.0, 30.0))
        .with_direction(LayoutDirection::Vertical)
        .with_spacing(5.0);

    let mut row = FlexBox::new(Dimension::Fixed(200.0), Dimension::Fixed(80.0))
        .direction(FlexDirection::Row)
        .gap(6.0)
        .padding(Padding::new(4.0, 8.0, 4.0, 8.0));
    row.add_child(fixed(40.0, 20.0));
    row.add_child(fixed(50.0, 30.0));

    root.add_child(Box::new(row));
    root.layout_children();

    assert_rendered_rects_close(
        "nested container final render",
        &mut root,
        400,
        300,
        &[
            Rect::new(38.0, 40.0, 40.0, 20.0),
            Rect::new(84.0, 35.0, 50.0, 30.0),
        ],
    );
}

#[test]
pub(super) fn container_recursively_layouts_nested_non_flex_children_before_positioning() {
    let mut root = Container::new(320.0, 200.0)
        .with_padding(Padding::new(10.0, 10.0, 10.0, 10.0))
        .with_direction(LayoutDirection::Vertical)
        .with_spacing(12.0);

    let nested = Container::new(200.0, 60.0)
        .with_padding(Padding::new(8.0, 8.0, 8.0, 8.0))
        .with_direction(LayoutDirection::Horizontal)
        .with_spacing(6.0)
        .with_alignment(Alignment::Center);

    root.add_child(Box::new(nested));
    root.layout_children();

    {
        let nested = root
            .children_mut()
            .get_mut(0)
            .and_then(|child| child.as_any_mut().downcast_mut::<Container>())
            .expect("nested container");

        nested.add_child(fixed(40.0, 20.0));
        nested.add_child(fixed(30.0, 30.0));
    }

    root.layout_children();

    let nested_rects = {
        let nested = root
            .children_mut()
            .get_mut(0)
            .and_then(|child| child.as_any_mut().downcast_mut::<Container>())
            .expect("nested container");
        nested.get_child_rects()
    };

    assert_rects_close(
        "root nested container placement",
        &root.get_child_rects(),
        &[Rect::new(10.0, 10.0, 200.0, 60.0)],
    );
    assert_rects_close(
        "nested non-flex child layout",
        &nested_rects,
        &[
            Rect::new(8.0, 20.0, 40.0, 20.0),
            Rect::new(54.0, 15.0, 30.0, 30.0),
        ],
    );
    assert_rendered_rects_close(
        "nested non-flex child final render",
        &mut root,
        320,
        200,
        &[
            Rect::new(18.0, 30.0, 40.0, 20.0),
            Rect::new(64.0, 25.0, 30.0, 30.0),
        ],
    );
}
