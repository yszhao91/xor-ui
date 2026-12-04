//! Grid→动态内联Input焦点交接必须保留原编辑器及文本捕获，不产生作者改值。
use super::*;
use crate::core::{Theme, Transform2D, WindowEvent};
fn root(runtime: &mut crate::UiRuntime) -> &mut PropertyGrid {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn inline_text_number_vector_runtime_focus_handoff_preserves_drag_selection() {
    for item in [
        PropertyGridItem::text("value", "文本", "A你BC"),
        PropertyGridItem::number("value", "数字", 12345.0),
        PropertyGridItem::vector("value", "向量", [12345.0, 67890.0, 11111.0]),
    ] {
        let source = item.value.clone();
        let vector = matches!(source, PropertyGridValue::Vector(_));
        let grid = PropertyGrid::new(vec![PropertyGridSection::new(
            "section",
            "属性",
            vec![item],
        )])
        .size(560.0, 220.0)
        .position(20.0, 30.0);
        let grid_id = grid.id;
        let mut runtime = crate::UiRuntime::new(grid);
        runtime
            .root_mut()
            .update_transform(&Transform2D::identity());
        runtime.render(&mut UIRenderContext::new_headless(620, 320, Theme::light()));
        let grid = root(&mut runtime);
        let field = grid.property_field_rect("value").unwrap();
        let field = if vector {
            axis_text_rects(vector_axis_rects(value_rect(field, &grid.sections[0].items[0]), 3)[0])
                .1
        } else {
            field
        };
        let field = grid.transform.local_rect_to_world(field);
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
            field.x + field.width / 2.0,
            field.y + field.height / 2.0,
        )));
        assert_eq!(
            runtime.focused(),
            Some(grid_id),
            "新建Input首帧仍由稳定Grid承接焦点"
        );
        runtime.render(&mut UIRenderContext::new_headless(620, 320, Theme::light()));
        let input = &root(&mut runtime).edit.as_ref().unwrap().input;
        let input_id = input.id();
        let text = input.value().to_string();
        let rect = input.transform().local_rect_to_world(input.local_bounds());
        let start = Point::new(rect.x + 1.0, rect.y + rect.height / 2.0);
        let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
        assert_eq!(down.focused, Some(input_id));
        assert_eq!(down.pointer_capture, Some(input_id));
        assert!(
            root(&mut runtime).edit.is_some(),
            "Blur(Grid)是内部交接，不能销毁刚捕获的Input"
        );
        let outside = Point::new(1000.0, rect.y + 100.0);
        runtime.dispatch_event(&UiEvent::pointer_move(outside));
        assert_eq!(
            root(&mut runtime)
                .edit
                .as_ref()
                .unwrap()
                .input
                .selected_text(),
            Some(text.clone())
        );
        assert_eq!(root(&mut runtime).value("value"), Some(&source));
        assert!(root(&mut runtime).take_action().is_none());
        assert!(root(&mut runtime).drag.is_none());
        let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
        assert!(up.pointer_capture.is_none());
        assert_eq!(up.focused, Some(input_id));
        assert_eq!(
            root(&mut runtime)
                .edit
                .as_ref()
                .unwrap()
                .input
                .selected_text(),
            Some(text)
        );
        runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
        assert!(root(&mut runtime).edit.is_none());
        assert_eq!(root(&mut runtime).value("value"), Some(&source));
        assert!(root(&mut runtime).take_action().is_none());
    }
}
