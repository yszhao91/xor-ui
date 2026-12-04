//! 数值编辑的独立不变量：有限性、原值往返与步进草稿历史。
use super::*;

#[test]
fn scalar_vector_and_color_reject_nonfinite_and_overflow_values() {
    for source in ["NaN", "inf", "-inf", "1e999"] {
        assert!(
            PropertyEditorKind::Number
                .parse(source, &PropertyGridValue::Number(0.0))
                .is_err()
        );
        assert!(
            PropertyEditorKind::Vector
                .parse(
                    &format!("1, {source}, 3"),
                    &PropertyGridValue::Vector(vec![0.0; 3])
                )
                .is_err()
        );
        assert!(
            PropertyEditorKind::Color
                .parse(
                    &format!("1, {source}, 0, 1"),
                    &PropertyGridValue::Color([0.0; 4])
                )
                .is_err()
        );
    }
    assert!(
        PropertyEditorKind::Color
            .parse("1e300, 0, 0, 1", &PropertyGridValue::Color([0.0; 4]))
            .is_err()
    );
    assert_eq!(
        PropertyEditorKind::Number
            .parse("1.25e-6", &PropertyGridValue::Number(0.0))
            .unwrap(),
        PropertyGridValue::Number(1.25e-6)
    );
}

fn grid(value: PropertyGridValue) -> PropertyGrid {
    PropertyGrid::new(vec![PropertyGridSection::new(
        "object",
        "对象",
        vec![PropertyGridItem::new("value", "值", value)],
    )])
}

#[test]
fn entering_and_committing_numeric_values_without_edit_preserves_exact_bits() {
    let precise = 1234567.123456789_f64;
    let tiny = 0.0000000123456789_f64;
    for value in [
        PropertyGridValue::Number(precise),
        PropertyGridValue::Vector(vec![precise, tiny, -precise]),
    ] {
        let mut grid = grid(value.clone());
        assert!(grid.begin_edit_by_key("value", &mut crate::EventCtx::default()));
        assert!(!grid.commit_edit());
        assert_eq!(grid.value("value"), Some(&value));
        assert!(grid.take_action().is_none());
    }
}

#[test]
fn axis_step_is_undoable_and_invalid_draft_never_commits() {
    let mut grid = grid(PropertyGridValue::Number(1.123456789));
    assert!(grid.begin_edit_by_key("value", &mut crate::EventCtx::default()));
    let original = grid.edit.as_ref().unwrap().input.value().to_string();
    assert!(grid.adjust_edit_value(1.0));
    assert!(grid.edit.as_mut().unwrap().input.undo_text());
    assert_eq!(grid.edit.as_ref().unwrap().input.value(), original);
    grid.edit.as_mut().unwrap().input.set_value("NaN");
    assert!(!grid.commit_edit());
    assert!(grid.edit.is_some());
    assert!(grid.last_error.is_some());
    assert_eq!(
        grid.value("value"),
        Some(&PropertyGridValue::Number(1.123456789))
    );
    assert!(grid.take_action().is_none());
}
