//! 普通文本首个Down即可选中文字，首Down之后不靠render补齐字形或第二次Click。
use super::*;
use crate::core::{Theme, Transform2D, WindowEvent};
fn root(runtime: &mut crate::UiRuntime) -> &mut PropertyGrid {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn text_field_first_pointer_gesture_uses_real_glyphs_and_keeps_author_value() {
    let source = PropertyGridValue::Text("A你BC é".to_string());
    let grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "object",
        "对象",
        vec![PropertyGridItem::text("name", "名称", "A你BC é")],
    )])
    .size(520.0, 240.0)
    .position(35.0, 45.0);
    let mut runtime = crate::UiRuntime::new(grid);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    let mut render = UIRenderContext::new_headless(620, 340, Theme::light());
    runtime.render(&mut render);
    assert!(root(&mut runtime).edit.is_none());
    let grid = root(&mut runtime);
    let field = grid
        .transform
        .local_rect_to_world(grid.property_field_rect("name").unwrap());
    let start = Point::new(
        field.x + 8.0 + render.measure_text("A", 13.0) + 0.1,
        field.y + field.height / 2.0,
    );
    let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
    let input = &root(&mut runtime)
        .edit
        .as_ref()
        .expect("首Down创建唯一Input")
        .input;
    let id = input.id();
    assert_eq!(down.pointer_capture, Some(id));
    assert_eq!(down.focused, Some(id));
    assert_eq!(
        input.cursor_position, 1,
        "实际中文整形边界，不用字符近似宽度"
    );
    assert!(root(&mut runtime).pressed_target.is_none());
    let middle = Point::new(
        field.x + 8.0 + render.measure_text("A你B", 13.0) - 0.1,
        start.y,
    );
    runtime.dispatch_event(&UiEvent::pointer_move(middle));
    assert_eq!(
        root(&mut runtime)
            .edit
            .as_ref()
            .unwrap()
            .input
            .selected_text()
            .as_deref(),
        Some("你B")
    );
    let outside = Point::new(field.right() + 500.0, field.bottom() + 100.0);
    runtime.dispatch_event(&UiEvent::pointer_move(outside));
    assert_eq!(
        root(&mut runtime)
            .edit
            .as_ref()
            .unwrap()
            .input
            .selected_text()
            .as_deref(),
        Some("你BC é")
    );
    let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(id));
    assert_eq!(root(&mut runtime).value("name"), Some(&source));
    assert!(root(&mut runtime).take_action().is_none());
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(runtime.pointer_capture().is_none());
    assert!(root(&mut runtime).edit.is_none());
    assert_eq!(root(&mut runtime).value("name"), Some(&source));
    assert!(root(&mut runtime).take_action().is_none());
}
#[test]
fn first_pointer_text_selection_preserves_numeric_scrub_and_disabled_mixed_fields() {
    for item in [
        PropertyGridItem::number("value", "数字", 12345.0),
        PropertyGridItem::vector("value", "向量", [12345.0, 67890.0]),
        PropertyGridItem::text("value", "只读", "A你BC").read_only(true),
        PropertyGridItem::text("value", "禁用", "A你BC").disabled(true),
        PropertyGridItem::new("value", "混合", PropertyGridValue::Mixed),
    ] {
        let numeric = matches!(
            item.value,
            PropertyGridValue::Number(_) | PropertyGridValue::Vector(_)
        );
        let selectable_read_only = item.read_only;
        let source = item.value.clone();
        let grid = PropertyGrid::new(vec![PropertyGridSection::new(
            "section",
            "属性",
            vec![item],
        )])
        .size(520.0, 240.0);
        let mut runtime = crate::UiRuntime::new(grid);
        runtime
            .root_mut()
            .update_transform(&Transform2D::identity());
        runtime.render(&mut UIRenderContext::new_headless(620, 340, Theme::light()));
        let grid = root(&mut runtime);
        let field = grid.property_field_rect("value").unwrap();
        let field = if let PropertyGridValue::Vector(values) = &source {
            // 首Down明确命中第一轴正文，不能把双轴中央间隔误当可scrub区域。
            vector_axis_rects(value_rect(field, &grid.sections[0].items[0]), values.len())[0]
        } else {
            field
        };
        let point = Point::new(field.x + field.width / 2.0, field.y + field.height / 2.0);
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        assert_eq!(root(&mut runtime).edit.is_some(), selectable_read_only);
        if selectable_read_only {
            assert!(
                root(&mut runtime)
                    .edit
                    .as_ref()
                    .unwrap()
                    .input
                    .config
                    .read_only
            );
        }
        assert_eq!(root(&mut runtime).drag.is_some(), numeric);
        runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
        assert!(runtime.pointer_capture().is_none());
        assert_eq!(root(&mut runtime).value("value"), Some(&source));
    }
}
