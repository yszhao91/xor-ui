//! Inspector 面板布局与选择标题回归。
use super::*;

#[test]
fn empty_inspector_does_not_invent_product_specific_components() {
    let state = EditorWorkbenchState::default();
    let inspector = state.selected_inspector();
    let grid = inspector.property_grid();

    assert!(grid.sections.is_empty());
    assert!(grid.config.editable);
    assert!(grid.value("position").is_none());
    assert!(grid.value("mesh_visible").is_none());
    assert!(grid.value("move_speed").is_none());
}

#[test]
fn inspector_sections_never_overlap() {
    for rect in [
        Rect::new(0.0, 0.0, 320.0, 580.0),
        Rect::new(0.0, 0.0, 210.0, 420.0),
    ] {
        let layout = InspectorLayout::new(rect, true);
        let inner = inset_rect(rect, 6.0);

        assert!(layout.header.bottom() <= layout.properties.y);
        assert!(layout.properties.bottom() <= layout.action.y);
        assert!(layout.action.bottom() <= inner.bottom() + 0.01);
    }
}

#[test]
fn multi_selection_header_never_impersonates_the_primary_entity() {
    assert_eq!(selection_title("geometry_4", 1), "geometry_4");
    assert_eq!(selection_title("geometry_4", 4), "已选择 4 项");
}
