//! 原属性表单回归断言保持不变。
use super::*;

#[test]
fn property_grid_renders_editor_surfaces() {
    let mut grid = inspector_grid();
    let mut ctx = UIRenderContext::new_headless(360, 180, Theme::light());
    let field_width = grid.property_field_rect("visible").unwrap().width;

    Component::render(&mut grid, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| (entry.rect.height - 30.0).abs() <= 0.01)
    );
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| (entry.rect.width - field_width).abs() <= 0.01)
    );
}

#[test]
fn property_grid_masks_passive_values_covered_by_inline_editor() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "geometry",
        "Geometry",
        vec![
            PropertyGridItem::number("radius", "Radius", 12.5),
            PropertyGridItem::number("length", "Length", 30.0),
        ],
    )]);
    let mut ctx = crate::core::EventCtx::default();

    assert!(grid.begin_edit_by_key("radius", &mut ctx));
    assert_eq!(
        grid.passive_value_mask(PropertyGridTarget::Item(0, 0)),
        PassiveValueMask::EntireField,
        "内联输入必须独占当前数值字段，禁止旧值在其下方重复绘制"
    );
    assert_eq!(
        grid.passive_value_mask(PropertyGridTarget::Item(0, 1)),
        PassiveValueMask::None,
        "编辑一个属性不能隐藏其他属性的被动值"
    );
}

#[test]
fn property_grid_masks_only_the_edited_vector_axis() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "transform",
        "Transform",
        vec![PropertyGridItem::vector(
            "position",
            "Position",
            [1.0, 2.0, 3.0],
        )],
    )]);
    let row = grid
        .rows()
        .into_iter()
        .find(|row| row.target == PropertyGridTarget::Item(0, 0))
        .expect("position row");
    let mut ctx = crate::core::EventCtx::default();

    assert_eq!(
        grid.begin_edit(0, 0, Some(1), row, &mut ctx),
        EventPropagation::Stop
    );
    assert_eq!(
        grid.passive_value_mask(PropertyGridTarget::Item(0, 0)),
        PassiveValueMask::VectorAxis(1),
        "向量编辑器只应替换当前轴，其他轴需要保留上下文"
    );
}

#[test]
fn asset_type_badge_does_not_render_with_hover_color_before_pointer_entry() {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "mesh_renderer",
        "Mesh Renderer",
        vec![PropertyGridItem::asset(
            "material",
            "Material",
            AssetReference::new("Material", "player", "player.mat"),
        )],
    )]);
    let theme = Theme::light();
    let mut ctx = UIRenderContext::new_headless(360, 180, theme.clone());
    let field_rect = grid
        .rows()
        .into_iter()
        .find(|row| row.target == PropertyGridTarget::Item(0, 0))
        .and_then(|row| row.field_rect)
        .expect("asset field rect");
    let expected = Rect::new(
        field_rect.x + 5.0,
        field_rect.y + 4.0,
        1.0,
        (field_rect.height - 8.0).max(1.0),
    );

    Component::render(&mut grid, &mut ctx);

    let badge = ctx.shape_renderer.debug_fill_rects().iter().find(|entry| {
        (entry.rect.x - expected.x).abs() <= 0.01
            && (entry.rect.y - expected.y).abs() <= 0.01
            && entry.rect.width >= expected.width
            && (entry.rect.height - expected.height).abs() <= 0.01
    });
    assert_eq!(
        badge.map(|entry| entry.color),
        Some(theme.colors.component),
        "资产类型标签应使用中性的静态组件颜色"
    );
    assert_ne!(theme.colors.component, theme.colors.component_hover);
}
