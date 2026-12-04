//! 原属性表单回归断言保持不变。
use super::*;

#[test]
fn property_grid_preserves_a_usable_field_on_narrow_inspectors() {
    let grid = inspector_grid().size(160.0, 180.0);
    let item_row = grid
        .rows()
        .into_iter()
        .find(|row| matches!(row.target, PropertyGridTarget::Item(0, 0)))
        .expect("first property row");
    let field = item_row.field_rect.expect("property field");

    assert!(
        field.width >= 88.0,
        "narrow inspector field was squeezed below a usable width: {field:?}"
    );
    assert!(field.right() <= grid.size.0 - grid.config.padding_x + 0.01);
}

#[test]
fn property_grid_filters_rows_and_scrolls_large_documents() {
    let items = (0..20)
        .map(|index| {
            PropertyGridItem::number(
                format!("property_{index}"),
                format!("Property {index}"),
                index as f64,
            )
        })
        .collect();
    let mut grid =
        PropertyGrid::new(vec![PropertyGridSection::new("data", "Data", items)]).size(320.0, 100.0);
    grid.update_transform(&Transform2D::identity());
    grid.set_query("property_19");
    assert_eq!(
        grid.rows()
            .iter()
            .filter(|row| matches!(row.target, PropertyGridTarget::Item(_, _)))
            .count(),
        1
    );

    grid.set_query("");
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Wheel(crate::core::WheelEvent {
                modifiers: Default::default(),
                delta_x: 0.0,
                delta_y: -48.0,
                wheel_type: crate::core::WheelType::Pixel,
                position: Point::new(160.0, 60.0),
            })
        ),
        EventPropagation::Stop
    );
    assert!(grid.scroll_offset() > 0.0);
}

#[test]
fn duplicate_property_names_keep_hover_and_active_state_in_exact_sections() {
    let asset = AssetReference::new("Material", "shared", "shared.mat");
    let mut grid = PropertyGrid::new(vec![
        PropertyGridSection::new(
            "mesh_renderer",
            "Mesh Renderer",
            vec![PropertyGridItem::asset(
                "material",
                "Material",
                asset.clone(),
            )],
        ),
        PropertyGridSection::new(
            "material_override",
            "Material Override",
            vec![PropertyGridItem::asset("material", "Material", asset)],
        ),
    ]);
    grid.update_transform(&Transform2D::identity());
    let first = grid
        .rows()
        .into_iter()
        .find(|row| row.target == PropertyGridTarget::Item(0, 0))
        .expect("first material row")
        .rect;
    let point = Point::new(first.x + first.width / 2.0, first.y + first.height / 2.0);
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_move(point)),
        EventPropagation::Stop
    );
    assert_eq!(grid.hovered_target, Some(PropertyGridTarget::Item(0, 0)));
    assert_ne!(grid.hovered_target, Some(PropertyGridTarget::Item(1, 0)));

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut ctx,
            &UiEvent::pointer_move(Point::new(10.0, 900.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(
        grid.hovered_target, None,
        "鼠标远离 Inspector 行后不能保留任何 hover"
    );

    Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_move(point));

    assert_eq!(
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::pointer_down(point)),
        EventPropagation::Stop
    );
    assert_eq!(grid.active_target, Some(PropertyGridTarget::Item(0, 0)));

    let id = grid.id.to_string();
    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut ctx,
            &UiEvent::Blur(crate::core::BlurEvent { target_id: id })
        ),
        EventPropagation::Stop
    );
    assert_eq!(grid.hovered_target, None);
    assert_eq!(grid.active_target, None);
}

#[test]
fn pointer_that_never_enters_inspector_cannot_create_hover() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "mesh_renderer",
        "Mesh Renderer",
        vec![PropertyGridItem::asset(
            "material",
            "Material",
            AssetReference::new("Material", "player", "player.mat"),
        )],
    )]);
    grid.update_transform(&Transform2D::translate(1_100.0, 100.0));
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(
        Component::handle_event(
            &mut grid,
            &mut ctx,
            &UiEvent::pointer_move(Point::new(180.0, 500.0))
        ),
        EventPropagation::Continue
    );
    assert_eq!(grid.hovered_target, None);
    assert_eq!(grid.active_target, None);
}
