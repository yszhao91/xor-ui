//! PropertyGrid 程序化编辑事务回归测试。

use super::*;
use crate::core::{EventCtx, TextEvent};

#[test]
fn programmatic_edit_replaces_the_complete_existing_value() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "geometry",
        "Geometry",
        vec![PropertyGridItem::number("radius", "Radius", 12.5)],
    )]);
    let mut ctx = EventCtx::default();

    assert!(grid.begin_edit_by_key("radius", &mut ctx));
    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::Text(TextEvent::new("40"))),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::key_down(KeyCode::Enter)),
        EventPropagation::Stop
    );
    assert_eq!(grid.value("radius"), Some(&PropertyGridValue::Number(40.0)));
}
