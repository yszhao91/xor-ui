//! Slider component showcase.

use super::layout_helpers::*;
use std::collections::HashMap;
use xor_ui::data_entry::slider::Slider;
use xor_ui::layout::{AlignItems, VBox};

pub struct SliderShowcase {
    pub container: VBox,
}

impl SliderShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Slider 滑动输入条",
            "滑动型输入器，覆盖单值、范围、禁用、步长、标记点和自定义范围。",
        );

        let mut basic = create_example_section(
            "Basic",
            "单值 Slider 展示当前值，并支持 hover、pressed 和拖拽状态。",
        );
        let mut basic_row = create_horizontal_example_container().align_items(AlignItems::Center);
        basic_row.add_child(Box::new(Slider::new(30.0)));
        basic_row.add_child(Box::new(Slider::new(50.0)));
        basic.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic));

        let mut states = create_example_section(
            "States",
            "禁用态拒绝交互；范围选择使用双把手并保持轨道填充。",
        );
        let mut state_row = create_horizontal_example_container().align_items(AlignItems::Center);
        state_row.add_child(Box::new(Slider::new(40.0).disabled(true)));
        state_row.add_child(Box::new(Slider::new_range((20.0, 60.0))));
        states.add_child(Box::new(state_row));
        container.add_child(Box::new(states));

        let mut constraints = create_example_section(
            "Step and marks",
            "步长、标记点和自定义范围使用同一 SliderBuilder。",
        );
        let mut marks = HashMap::new();
        marks.insert(0, "0C".to_string());
        marks.insert(26, "26C".to_string());
        marks.insert(37, "37C".to_string());
        marks.insert(100, "100C".to_string());

        let mut constraint_row =
            create_horizontal_example_container().align_items(AlignItems::Center);
        constraint_row.add_child(Box::new(Slider::new(20.0).step(10.0)));
        constraint_row.add_child(Box::new(Slider::new(37.0).marks(marks)));
        constraint_row.add_child(Box::new(
            Slider::builder()
                .min(0.0)
                .max(1000.0)
                .step(10.0)
                .default_value(500.0)
                .build(),
        ));
        constraints.add_child(Box::new(constraint_row));
        container.add_child(Box::new(constraints));

        container.layout_children();

        Self { container }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_showcase_sections_stack_vertically() {
        let showcase = SliderShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(rects.len() >= 4);
        for pair in rects.windows(2) {
            assert!(
                pair[1].y > pair[0].y,
                "showcase rows should stay vertically ordered"
            );
            assert_eq!(pair[1].x, pair[0].x);
        }
    }
}
