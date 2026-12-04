//! 原所有者的measurement职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn container_measures_dirty_percent_flex_child_before_positioning() {
    let mut root = Container::new(300.0, 200.0)
        .with_padding(Padding::new(10.0, 10.0, 10.0, 10.0))
        .with_direction(LayoutDirection::Vertical);

    let mut child = FlexBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Row)
        .gap(8.0);
    child.add_child(fixed(40.0, 20.0));

    root.add_child(Box::new(child));
    root.layout_children();

    assert_rects_close(
        "container flex child measured rect",
        &root.get_child_rects(),
        &[Rect::new(10.0, 10.0, 280.0, 20.0)],
    );
    assert_rendered_rects_close(
        "container flex child final render",
        &mut root,
        300,
        200,
        &[Rect::new(10.0, 10.0, 40.0, 20.0)],
    );
}

#[test]
pub(super) fn grid_uses_laid_out_flex_child_height_for_next_row() {
    let mut flex_child =
        FlexBox::new(Dimension::Percent(100.0), Dimension::Auto).direction(FlexDirection::Row);
    flex_child.add_child(fixed(20.0, 30.0));

    let mut layout = Grid::new(200.0, 100.0)
        .columns(4)
        .row_gap(5.0)
        .add_child(Box::new(flex_child), 4)
        .add_child(fixed(10.0, 10.0), 4);

    layout.layout_children();

    assert_rects_close(
        "grid flex child row height",
        &layout.get_child_rects(),
        &[
            Rect::new(0.0, 0.0, 200.0, 30.0),
            Rect::new(0.0, 35.0, 10.0, 10.0),
        ],
    );
    assert_rendered_rects_close(
        "grid flex child final render",
        &mut layout,
        200,
        100,
        &[
            Rect::new(0.0, 0.0, 20.0, 30.0),
            Rect::new(0.0, 35.0, 10.0, 10.0),
        ],
    );
}

#[test]
pub(super) fn divider_bounds_match_orientation_and_thickness() {
    let horizontal = Divider::horizontal(120.0).thickness(2.0);
    let vertical = Divider::vertical(90.0).thickness(3.0);

    assert_rects_close(
        "divider horizontal",
        &[horizontal.local_bounds()],
        &[Rect::new(0.0, 0.0, 120.0, 2.0)],
    );
    assert_rects_close(
        "divider vertical",
        &[vertical.local_bounds()],
        &[Rect::new(0.0, 0.0, 3.0, 90.0)],
    );
}

#[test]
pub(super) fn responsive_showcase_style_rows_can_measure_as_full_width_children() {
    let mut root = Container::new(360.0, 240.0)
        .with_padding(Padding::new(12.0, 12.0, 12.0, 12.0))
        .with_direction(LayoutDirection::Vertical)
        .with_spacing(16.0);

    let mut row = FlexBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Row)
        .gap(20.0)
        .align_items(xor_ui::AlignItems::Center);
    row.add_child(fixed(120.0, 32.0));
    row.add_child(fixed(120.0, 32.0));
    row.add_child(fixed(120.0, 32.0));

    root.add_child(Box::new(row));
    root.layout_children();

    assert_rects_close(
        "responsive showcase row child rect",
        &root.get_child_rects(),
        &[Rect::new(12.0, 12.0, 336.0, 32.0)],
    );
    let rects = rendered_test_rects(&mut root, 360, 240);
    assert_eq!(rects.len(), 3);
    assert!(rects[0].x < rects[1].x && rects[1].x < rects[2].x);
    for rect in rects {
        assert_close("responsive row y", rect.y, 12.0);
        assert_close("responsive row width", rect.width, 120.0);
        assert_close("responsive row height", rect.height, 32.0);
        assert!(rect.x.is_finite());
    }
}
