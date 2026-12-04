//! 水平容器安全垂直对齐：首端不藏到负坐标，末端能真实滚到视口底。
use super::*;
use crate::core::Overflow;

fn horizontal(kind: usize, end: bool, overflow: Overflow) -> Box<dyn Component> {
    let child = row(Rc::new(Cell::new(400.0)), Rc::new(Cell::new(0)));
    match kind {
        0 => {
            let mut parent = Container::new(200.0, 100.0)
                .with_direction(LayoutDirection::Horizontal)
                .with_alignment(if end {
                    Alignment::End
                } else {
                    Alignment::Center
                })
                .with_overflow(overflow);
            parent.add_child(child);
            Box::new(parent)
        }
        1 => Box::new(
            Space::new(200.0, 100.0)
                .direction(SpaceDirection::Horizontal)
                .align(if end {
                    SpaceAlign::End
                } else {
                    SpaceAlign::Center
                })
                .overflow(overflow)
                .add_child(child),
        ),
        2 => {
            let mut parent = FlexBox::horizontal(200.0, 100.0)
                .align_items(if end {
                    AlignItems::FlexEnd
                } else {
                    AlignItems::Center
                })
                .overflow(overflow);
            parent.add_child(child);
            Box::new(parent)
        }
        _ => unreachable!(),
    }
}

#[test]
fn horizontal_center_and_end_overflow_keep_initial_and_terminal_content_accessible() {
    for kind in 0..3 {
        for end in [false, true] {
            for overflow in [Overflow::Auto, Overflow::Scroll] {
                let mut runtime = crate::UiRuntime::from_boxed(horizontal(kind, end, overflow));
                runtime
                    .root_mut()
                    .update_transform(&Transform2D::identity());
                let mut ctx = UIRenderContext::new_headless(200, 100, Theme::light());
                runtime.root_mut().render(&mut ctx);
                assert!(
                    ctx.shape_renderer
                        .debug_fill_rects()
                        .iter()
                        .any(|fill| fill.color != FILL && fill.rect.x >= 188.0),
                    "水平容器 {kind} 初始无滚动条"
                );
                runtime.root_mut().visit_children_mut(&mut |child| {
                    assert_eq!(
                        child.transform().local_transform.translation().1,
                        0.0,
                        "首端必须可达"
                    );
                });
                assert!(
                    runtime
                        .dispatch_event(&wheel(WheelType::Pixel, -10000.0))
                        .consumed
                );
                runtime.root_mut().visit_children_mut(&mut |child| {
                    assert_eq!(
                        child
                            .transform()
                            .local_rect_to_world(child.local_bounds())
                            .bottom(),
                        100.0,
                        "末端必须可滚到视口底"
                    );
                });
                assert!(
                    runtime
                        .dispatch_event(&wheel(WheelType::Pixel, 10000.0))
                        .consumed
                );
                runtime.root_mut().visit_children_mut(&mut |child| {
                    assert_eq!(
                        child
                            .transform()
                            .local_rect_to_world(child.local_bounds())
                            .y,
                        0.0
                    );
                });
            }
        }
    }
}

#[test]
fn explicit_non_scrolling_container_alignment_keeps_original_negative_position() {
    for (end, y) in [(false, -150.0), (true, -300.0)] {
        for overflow in [Overflow::Visible, Overflow::Hidden] {
            let mut parent = horizontal(0, end, overflow);
            parent.layout();
            parent.visit_children_mut(&mut |child| {
                assert_eq!(child.transform().local_transform.translation().1, y)
            });
        }
    }
}
