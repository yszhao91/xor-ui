//! 原所有者的scrolling职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn scrollview_clamps_offsets_and_reports_visual_child_rects() {
    let config = ScrollViewConfig {
        direction: ScrollDirection::Both,
        smooth_scroll: false,
        ..Default::default()
    };

    let mut layout = ScrollView::with_bounds(config, 0.0, 0.0, 100.0, 80.0);
    layout.set_content_size(220.0, 180.0);
    layout.add_child(fixed(50.0, 30.0));
    layout.scroll_to(500.0, 500.0);

    assert_close("scroll target x", layout.get_target_offset().x, 120.0);
    assert_close("scroll target y", layout.get_target_offset().y, 100.0);
    assert_close("content offset x", layout.get_content_offset().x, -120.0);
    assert_close("content offset y", layout.get_content_offset().y, -100.0);
    assert_rects_close(
        "scroll visual rect",
        &layout.get_child_visual_rects(),
        &[Rect::new(-120.0, -100.0, 50.0, 30.0)],
    );
    assert_rendered_rects_close("scroll visual final render", &mut layout, 100, 80, &[]);
}

#[test]
pub(super) fn scrollview_forwards_events_to_scrolled_child_world_rect() {
    let config = ScrollViewConfig {
        direction: ScrollDirection::Both,
        smooth_scroll: false,
        ..Default::default()
    };

    let hits = Rc::new(Cell::new(0));
    let mut probe = EventProbe::new(80.0, 20.0, hits.clone());
    probe.transform_mut().set_position(0.0, 60.0);

    let mut layout = ScrollView::with_bounds(config, 20.0, 30.0, 200.0, 100.0);
    layout.set_content_size(200.0, 200.0);
    layout.add_child(Box::new(probe));
    layout
        .transform_mut()
        .update_world_transform(&Transform2D::identity());
    layout.layout_children();
    layout.scroll_to(0.0, 40.0);

    let result = Component::handle_event(
        &mut layout,
        &mut xor_ui::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(30.0, 55.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    assert_eq!(hits.get(), 1);
}

#[test]
pub(super) fn scrollview_recomputes_measured_content_size_when_child_shrinks() {
    let config = ScrollViewConfig {
        direction: ScrollDirection::Both,
        smooth_scroll: false,
        ..Default::default()
    };

    let shared_size = Rc::new(Cell::new((180.0, 160.0)));
    let mut layout = ScrollView::with_bounds(config, 0.0, 0.0, 100.0, 80.0);
    layout.add_child(Box::new(ResizableBox::new(shared_size.clone())));

    layout.layout_children();
    layout.scroll_to(500.0, 500.0);
    assert_close(
        "initial scroll target x",
        layout.get_target_offset().x,
        80.0,
    );
    assert_close(
        "initial scroll target y",
        layout.get_target_offset().y,
        80.0,
    );

    shared_size.set((60.0, 40.0));
    layout.layout_children();

    assert_close("shrunk scroll target x", layout.get_target_offset().x, 0.0);
    assert_close("shrunk scroll target y", layout.get_target_offset().y, 0.0);
    assert_rects_close(
        "shrunk scroll visual rect",
        &layout.get_child_visual_rects(),
        &[Rect::new(0.0, 0.0, 60.0, 40.0)],
    );
}

#[test]
pub(super) fn scrollview_measures_child_extent_from_positioned_non_flex_content() {
    let config = ScrollViewConfig {
        direction: ScrollDirection::Both,
        smooth_scroll: false,
        ..Default::default()
    };

    let mut content = Container::new(180.0, 140.0)
        .with_padding(Padding::new(12.0, 16.0, 10.0, 14.0))
        .with_direction(LayoutDirection::Vertical)
        .with_spacing(18.0);
    content.add_child(fixed(70.0, 30.0));
    content.add_child(fixed(110.0, 50.0));

    let mut layout = ScrollView::with_bounds(config, 0.0, 0.0, 100.0, 80.0);
    layout.add_child(Box::new(content));
    layout.layout_children();
    layout.scroll_to(500.0, 500.0);

    assert_close(
        "positioned content scroll target x",
        layout.get_target_offset().x,
        80.0,
    );
    assert_close(
        "positioned content scroll target y",
        layout.get_target_offset().y,
        60.0,
    );
    assert_rects_close(
        "positioned content scroll visual rect",
        &layout.get_child_visual_rects(),
        &[Rect::new(-80.0, -60.0, 180.0, 140.0)],
    );
}
