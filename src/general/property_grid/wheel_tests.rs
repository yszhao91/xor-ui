//! 原UiRuntime滚轮单位合同：鼠标行数与触控板像素应得到相同的可见位置。
use super::*;
use crate::core::{Point, Transform2D, WheelEvent, WheelType};

#[test]
fn property_wheel_line_and_pixel_units_navigate_equally_without_changing_author_values() {
    for (wheel_type, delta_y, expected) in [
        (WheelType::Line, -2.0, 64.0),
        (WheelType::Pixel, -64.0, 64.0),
        (WheelType::Page, -1.0, 160.0),
    ] {
        let grid = PropertyGrid::with_config(
            vec![PropertyGridSection::new(
                "values",
                "参数",
                (0..30)
                    .map(|index| {
                        PropertyGridItem::new(
                            format!("value_{index}"),
                            "参数",
                            PropertyGridValue::Number(index as f64),
                        )
                    })
                    .collect(),
            )],
            PropertyGridConfig {
                row_height: 32.0,
                ..Default::default()
            },
        )
        .size(320.0, 160.0);
        let mut runtime = crate::UiRuntime::new(grid);
        runtime
            .root_mut()
            .update_transform(&Transform2D::identity());
        let outcome = runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
            modifiers: Default::default(),
            position: Point::new(20.0, 70.0),
            delta_x: 0.0,
            delta_y,
            wheel_type,
        }));
        assert!(outcome.consumed && outcome.redraw_requested);
        let grid = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<PropertyGrid>()
            .unwrap();
        assert_eq!(grid.scroll_offset(), expected);
        assert_eq!(grid.value("value_0"), Some(&PropertyGridValue::Number(0.0)));
        let maximum = grid.content_height() - grid.size.1;
        runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
            modifiers: Default::default(),
            position: Point::new(20.0, 70.0),
            delta_x: 0.0,
            delta_y: -10000.0,
            wheel_type: WheelType::Pixel,
        }));
        let grid = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<PropertyGrid>()
            .unwrap();
        assert_eq!(grid.scroll_offset(), maximum);
        assert_eq!(
            grid.value("value_29"),
            Some(&PropertyGridValue::Number(29.0))
        );
    }
}
