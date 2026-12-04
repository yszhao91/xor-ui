//! 原所有者的flexbox职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn flexbox_row_padding_gap_margin_and_center_alignment_match_theory() {
    let mut layout = FlexBox::new(Dimension::Fixed(300.0), Dimension::Fixed(100.0))
        .direction(FlexDirection::Row)
        .gap(10.0)
        .padding(Padding::new(8.0, 12.0, 8.0, 12.0));

    layout.add_child(fixed_with_props(
        50.0,
        20.0,
        LayoutProps::new().margin_trbl(2.0, 3.0, 4.0, 5.0),
    ));
    layout.add_child(fixed_with_props(
        70.0,
        30.0,
        LayoutProps::new().margin_trbl(0.0, 0.0, 0.0, 0.0),
    ));

    layout.layout_children();

    assert_rects_close(
        "flex row",
        &layout.get_child_rects(),
        &[
            Rect::new(17.0, 39.0, 50.0, 20.0),
            Rect::new(80.0, 35.0, 70.0, 30.0),
        ],
    );
    assert_rendered_rects_close(
        "flex row final render",
        &mut layout,
        300,
        100,
        &[
            Rect::new(17.0, 39.0, 50.0, 20.0),
            Rect::new(80.0, 35.0, 70.0, 30.0),
        ],
    );
}

#[test]
pub(super) fn flexbox_row_auto_height_uses_intrinsic_cross_size_not_parent_height() {
    let mut layout = FlexBox::new(Dimension::Fixed(300.0), Dimension::Auto)
        .direction(FlexDirection::Row)
        .gap(10.0)
        .padding(Padding::new(8.0, 12.0, 8.0, 12.0));
    layout.set_available_size(300.0, 750.0);
    layout.add_child(fixed(50.0, 20.0));
    layout.add_child(fixed(70.0, 30.0));

    layout.layout_children();

    assert_rects_close(
        "flex row auto height",
        &layout.get_child_rects(),
        &[
            Rect::new(12.0, 13.0, 50.0, 20.0),
            Rect::new(72.0, 8.0, 70.0, 30.0),
        ],
    );
    assert_rects_close(
        "flex row auto height bounds",
        &[layout.local_bounds()],
        &[Rect::new(0.0, 0.0, 300.0, 46.0)],
    );
    assert_rendered_rects_close(
        "flex row auto height final render",
        &mut layout,
        300,
        750,
        &[
            Rect::new(12.0, 13.0, 50.0, 20.0),
            Rect::new(72.0, 8.0, 70.0, 30.0),
        ],
    );
}

#[test]
pub(super) fn flexbox_column_space_between_uses_gap_plus_distributed_space() {
    let mut layout = FlexBox::new(Dimension::Fixed(120.0), Dimension::Fixed(200.0))
        .direction(FlexDirection::Column)
        .justify_content(JustifyContent::SpaceBetween)
        .gap(10.0);

    layout.add_child(fixed(40.0, 20.0));
    layout.add_child(fixed(50.0, 30.0));
    layout.add_child(fixed(60.0, 40.0));

    layout.layout_children();

    assert_rects_close(
        "flex column space-between",
        &layout.get_child_rects(),
        &[
            Rect::new(0.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 75.0, 50.0, 30.0),
            Rect::new(0.0, 160.0, 60.0, 40.0),
        ],
    );
    assert_rendered_rects_close(
        "flex column space-between final render",
        &mut layout,
        120,
        200,
        &[
            Rect::new(0.0, 0.0, 40.0, 20.0),
            Rect::new(0.0, 75.0, 50.0, 30.0),
            Rect::new(0.0, 160.0, 60.0, 40.0),
        ],
    );
}

#[test]
pub(super) fn flexbox_empty_percent_resolves_against_available_size() {
    let mut layout = FlexBox::new(Dimension::Percent(50.0), Dimension::Percent(25.0));

    layout.set_available_size(400.0, 200.0);
    layout.layout_children();

    assert_rects_close(
        "empty percent flexbox",
        &[layout.local_bounds()],
        &[Rect::new(0.0, 0.0, 200.0, 50.0)],
    );
}
