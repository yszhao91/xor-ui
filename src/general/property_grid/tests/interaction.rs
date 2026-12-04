//! 原属性表单回归断言保持不变。
use super::*;

#[test]
fn property_grid_toggles_bool_and_opens_select_without_changing_value() {
    let mut grid = inspector_grid();
    grid.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(300.0, 282.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(grid.value("visible"), Some(&PropertyGridValue::Bool(false)));
    assert_eq!(grid.take_changed_key().as_deref(), Some("visible"));

    let mut runtime = crate::core::UiRuntime::new(grid.position(120.0, 230.0));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(300.0, 312.0)));
    {
        let grid = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<PropertyGrid>()
            .unwrap();
        assert!(grid.select_edit.as_ref().unwrap().select.is_open);
        assert_eq!(grid.value("mode").unwrap().display_text(), "Lit");
        assert!(grid.changed_key().is_none());
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let grid = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<PropertyGrid>()
        .unwrap();
    assert_eq!(
        grid.value("mode"),
        Some(&PropertyGridValue::Select {
            selected: "Wireframe".to_string(),
            options: vec!["Lit".to_string(), "Wireframe".to_string()],
        })
    );
    assert_eq!(grid.changed_key(), Some("mode"));
    assert!(grid.select_edit.is_none());
}

#[test]
fn property_grid_collapses_sections_and_hides_rows() {
    let mut grid = inspector_grid();
    grid.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(40.0, 50.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(grid.is_section_expanded("render"), Some(false));

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(160.0, 80.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(grid.hovered_key(), None);
}

#[test]
fn property_grid_vector_axis_supports_free_numeric_editing() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "transform",
        "Transform",
        vec![PropertyGridItem::vector(
            "position",
            "Position",
            [1.0, 2.0, 3.0],
        )],
    )])
    .position(20.0, 30.0);
    grid.config.vector_step = 0.5;
    grid.update_transform(&Transform2D::translate(100.0, 200.0));

    let field = grid.property_field_rect("position").expect("向量字段");
    let item = &grid.sections[0].items[0];
    let axis = grid
        .transform
        .local_rect_to_world(vector_axis_rects(value_rect(field, item), 3)[1]);
    let point = Point::new(axis.x + axis.width / 2.0, axis.y + axis.height / 2.0);
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Backspace)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Text(crate::core::TextEvent::new("2.5"))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        grid.value("position"),
        Some(&PropertyGridValue::Vector(vec![1.0, 2.5, 3.0]))
    );
    assert_eq!(grid.take_changed_key().as_deref(), Some("position"));
}

#[test]
fn property_grid_reset_restores_default_and_emits_structured_action() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "physics",
        "Physics",
        vec![PropertyGridItem::number("mass", "Mass", 1.0)],
    )]);
    assert!(grid.set_value("mass", PropertyGridValue::Number(8.0)));
    grid.take_changed_key();
    grid.update_transform(&Transform2D::identity());
    let field = grid.property_field_rect("mass").unwrap();
    let reset_point = Point::new(field.right() - 12.0, field.y + field.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(reset_point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(grid.value("mass"), Some(&PropertyGridValue::Number(1.0)));
    assert_eq!(
        grid.take_action(),
        Some(PropertyGridAction::PropertyReset {
            section_key: "physics".to_string(),
            property_key: "mass".to_string(),
            value: PropertyGridValue::Number(1.0),
        })
    );
}

#[test]
fn property_grid_scrubs_numbers_with_preview_and_single_commit() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "movement",
        "Movement",
        vec![PropertyGridItem::number("speed", "Speed", 6.0)],
    )]);
    grid.config.number_step = 0.5;
    grid.update_transform(&Transform2D::identity());
    let start = Point::new(180.0, 53.0);
    let end = Point::new(196.0, 53.0);
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_down(start)),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_move(end)),
        EventPropagation::Stop
    );
    assert_eq!(grid.value("speed"), Some(&PropertyGridValue::Number(8.0)));
    assert_eq!(
        grid.take_action(),
        Some(PropertyGridAction::ValuePreviewed {
            section_key: "movement".to_string(),
            property_key: "speed".to_string(),
            value: PropertyGridValue::Number(8.0),
        })
    );
    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_up(end)),
        EventPropagation::Stop
    );
    assert_eq!(
        grid.take_action(),
        Some(PropertyGridAction::ValueDragCommitted {
            section_key: "movement".to_string(),
            property_key: "speed".to_string(),
            value: PropertyGridValue::Number(8.0),
        })
    );
}

#[test]
fn property_grid_requests_asset_picker_without_owning_an_asset_registry() {
    let current = AssetReference::new("Material", "player_material", "player.mat");
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "renderer",
        "Renderer",
        vec![PropertyGridItem::asset(
            "material",
            "Material",
            current.clone(),
        )],
    )]);
    grid.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(180.0, 53.0))
        ),
        EventPropagation::Stop
    );
    assert!(matches!(
        grid.take_action(),
        Some(PropertyGridAction::AssetPickerRequested {
            section_key,
            property_key,
            current: emitted,
            ..
        }) if section_key == "renderer"
            && property_key == "material"
            && emitted == current
    ));
}
