//! 真运行时取消选择不会隐式改值或遗留字段遮罩。
use super::*;

#[test]
fn runtime_cancelled_select_keeps_author_value_and_releases_inline_state() {
    for cancel in [
        UiEvent::key_down(KeyCode::Escape),
        UiEvent::key_down(KeyCode::Tab),
        UiEvent::pointer_down(Point::new(800.0, 600.0)),
    ] {
        let grid = PropertyGrid::new(vec![PropertyGridSection::new(
            "surface",
            "表面",
            vec![PropertyGridItem::select(
                "mode",
                "模式",
                "Lit",
                ["Lit", "Wireframe"],
            )],
        )]);
        let field = grid.property_field_rect("mode").unwrap();
        let mut runtime = crate::core::UiRuntime::new(grid);
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
            field.x + 8.0,
            field.y + 8.0,
        )));
        assert_eq!(runtime.overlays().len(), 1);
        runtime.dispatch_event(&cancel);
        assert!(runtime.overlays().is_empty());
        let grid = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<PropertyGrid>()
            .unwrap();
        assert!(!grid.is_editing_text_field());
        assert_eq!(grid.value("mode").unwrap().display_text(), "Lit");
        assert!(grid.take_action().is_none());
        assert!(grid.changed_key().is_none());
    }
}
