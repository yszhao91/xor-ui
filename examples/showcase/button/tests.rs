//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use xor_ui::{EventCtx, Point};

#[test]
fn click_counter_demo_increments_on_click() {
    let mut demo = ClickCounterDemo::new();
    demo.update_transform(&Transform2D::identity());

    assert_eq!(
        demo.handle_event(
            &mut EventCtx::default(),
            &UiEvent::pointer_click(Point::new(8.0, 12.0)),
        ),
        EventPropagation::Stop
    );
    assert_eq!(demo.count, 1);
}

#[test]
fn button_showcase_sections_stack_vertically() {
    let showcase = ButtonShowcase::new();
    let rects = showcase.container.get_child_rects();

    assert!(
        rects.len() >= 8,
        "coordinated page header and showcase sections should be present"
    );
    for pair in rects.windows(2) {
        assert!(
            pair[1].y > pair[0].y,
            "button showcase children should stack vertically: {:?} then {:?}",
            pair[0],
            pair[1]
        );
    }
}
