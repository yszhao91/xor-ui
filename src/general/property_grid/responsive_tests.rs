//! 原实际绘制与指针/文本/拖动/重置合同，覆盖窄 Inspector 的轴几何。
use super::*;
use crate::core::{EventCtx, TextEvent, Theme, Transform2D};

fn position_row(grid: &PropertyGrid) -> PropertyGridRow {
    grid.rows()
        .into_iter()
        .find(|row| row.target == PropertyGridTarget::Item(0, 0))
        .unwrap()
}

fn position_axes(grid: &PropertyGrid) -> Vec<Rect> {
    let field = position_row(grid).field_rect.unwrap();
    vector_axis_rects(value_rect(field, &grid.sections[0].items[0]), 3)
}

fn center(grid: &PropertyGrid, rect: Rect) -> Point {
    let rect = grid.transform.local_rect_to_world(rect);
    Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn assert_same_world_rect(actual: Rect, expected: Rect) {
    // 子组件世界边界经过角点重组，父坐标约360px时f32舍入可差一个ULP；
    // 0.001逻辑像素远小于可见/命中误差，仍逐项验证实际位置与大小。
    for (name, actual, expected) in [
        ("x", actual.x, expected.x),
        ("y", actual.y, expected.y),
        ("width", actual.width, expected.width),
        ("height", actual.height, expected.height),
    ] {
        assert!(
            (actual - expected).abs() <= 0.001,
            "{name}: {actual} != {expected}"
        );
    }
}

#[test]
fn property_grid_responsive_contract_preserves_visible_axes_edit_drag_and_reset() {
    // 模拟224/320/480 Inspector扣除宿主边距，使用同一原PropertyGrid入口。
    for panel_width in [224.0, 320.0, 336.0, 384.0, 432.0, 480.0] {
        let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
            "transform",
            "变换",
            vec![PropertyGridItem::vector(
                "position",
                "位置",
                [0.0, 0.0, 0.0],
            )],
        )])
        .size(panel_width - 20.0, 240.0)
        .position(20.0, 30.0);
        grid.update_transform(&Transform2D::translate(100.0, 200.0));
        let initial = position_row(&grid).rect;
        let values = [-1999.5, 53.493, 1999.5];
        grid.set_value("position", PropertyGridValue::Vector(values.to_vec()));
        assert_eq!(
            position_row(&grid).rect,
            initial,
            "修改状态不能引发轴换行或滚动跳变"
        );
        let mut render = UIRenderContext::new_headless(800, 600, Theme::light());
        Component::render(&mut grid, &mut render);
        let field = position_row(&grid).field_rect.unwrap();
        assert!(
            render
                .shape_renderer
                .debug_fill_rects()
                .iter()
                .any(|entry| (entry.rect.width - field.width).abs() < 0.01
                    && (entry.rect.height - field.height).abs() < 0.01)
        );
        let axes = position_axes(&grid);
        let row = position_row(&grid);
        assert_eq!(row.rect.height, grid.config.row_height);
        let label = row.label_rect.unwrap();
        assert_eq!(
            label.y + label.height / 2.0,
            field.y + field.height / 2.0,
            "属性标签和向量必须在同一行居中"
        );
        assert_eq!(axes[0].y, axes[2].y, "XYZ始终横排");
        for (index, axis) in axes.iter().enumerate() {
            let text = axis_text_rects(*axis).1;
            let full = format_number(values[index]);
            let visible = crate::core::text_fit::fit_text(&render, &full, text.width, 13.0);
            assert!(render.measure_text(&visible, 13.0) <= text.width);
            assert!(
                visible == full || visible.is_empty() || visible.ends_with('…'),
                "被截断数字必须有省略标记，不能伪装成较小的坐标"
            );
        }
        let mut events = EventCtx::default();
        for axis in 0..3 {
            let axis_rect = position_axes(&grid)[axis];
            let rect = axis_text_rects(axis_rect).1;
            let point = center(&grid, rect);
            assert_eq!(
                Component::handle_event(&mut grid, &mut events, &UiEvent::pointer_click(point)),
                EventPropagation::Stop
            );
            let edit = grid.edit.as_mut().unwrap();
            assert_eq!(edit.vector_axis, Some(axis));
            assert_eq!(edit.input.local_bounds().width, rect.width);
            let edit_rect = edit
                .input
                .transform()
                .local_rect_to_world(edit.input.local_bounds());
            assert_same_world_rect(edit_rect, grid.transform.local_rect_to_world(rect));
            edit.input.select_all();
            Component::handle_event(
                &mut grid,
                &mut events,
                &UiEvent::Text(TextEvent::new("42.5")),
            );
            Component::handle_event(&mut grid, &mut events, &UiEvent::key_down(KeyCode::Enter));
            assert!(matches!(
                grid.take_action(),
                Some(PropertyGridAction::ValueChanged { .. })
            ));
        }
        assert_eq!(
            grid.value("position"),
            Some(&PropertyGridValue::Vector(vec![42.5; 3]))
        );
        let point = center(&grid, position_axes(&grid)[2]);
        Component::handle_event(&mut grid, &mut events, &UiEvent::pointer_down(point));
        Component::handle_event(
            &mut grid,
            &mut events,
            &UiEvent::pointer_move(Point::new(point.x + 16.0, point.y)),
        );
        assert!(
            matches!(grid.take_action(), Some(PropertyGridAction::ValuePreviewed { value: PropertyGridValue::Vector(values), .. }) if values[0] == 42.5 && values[1] == 42.5 && values[2] > 42.5)
        );
        Component::handle_event(
            &mut grid,
            &mut events,
            &UiEvent::pointer_up(Point::new(point.x + 16.0, point.y)),
        );
        assert!(matches!(
            grid.take_action(),
            Some(PropertyGridAction::ValueDragCommitted { .. })
        ));

        // 同一活动Input在缩窄与滚动后必须匹配新的轴位置，保留文本事务。
        let point = center(&grid, position_axes(&grid)[0]);
        Component::handle_event(&mut grid, &mut events, &UiEvent::pointer_click(point));
        grid.size = (204.0, 80.0);
        grid.set_scroll_offset(12.0);
        Component::render(&mut grid, &mut render);
        let rect = axis_text_rects(position_axes(&grid)[0]).1;
        let edit = grid.edit.as_ref().unwrap();
        assert_same_world_rect(
            edit.input
                .transform()
                .local_rect_to_world(edit.input.local_bounds()),
            grid.transform.local_rect_to_world(rect),
        );
        Component::handle_event(&mut grid, &mut events, &UiEvent::key_down(KeyCode::Escape));
        grid.size.1 = 240.0;
        grid.set_scroll_offset(0.0);
        let reset = PropertyGrid::reset_rect(&position_row(&grid)).unwrap();
        let point = center(&grid, reset);
        assert_eq!(
            Component::handle_event(&mut grid, &mut events, &UiEvent::pointer_click(point)),
            EventPropagation::Stop
        );
        assert_eq!(
            grid.value("position"),
            Some(&PropertyGridValue::Vector(vec![0.0; 3]))
        );
        assert!(matches!(
            grid.take_action(),
            Some(PropertyGridAction::PropertyReset { .. })
        ));
    }
}

#[test]
fn property_grid_vector_and_scalar_share_columns_and_keep_axis_badge_while_editing() {
    for width in [224.0, 336.0, 384.0, 432.0, 480.0] {
        let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
            "transform",
            "",
            vec![
                PropertyGridItem::vector("position", "位置", [0.0, 1.0, 2.0]),
                PropertyGridItem::number("speed", "速度", 5.0),
                PropertyGridItem::vector("orientation", "旋转", [0.0, 0.0, 0.0, 1.0]),
            ],
        )])
        .size(width, 240.0);
        let rows: Vec<_> = grid
            .rows()
            .into_iter()
            .filter(|row| matches!(row.target, PropertyGridTarget::Item(_, _)))
            .collect();
        let column_x = rows[0].field_rect.unwrap().x;
        for row in &rows {
            assert_eq!(
                row.field_rect.unwrap().x,
                column_x,
                "标量和向量必须共用标签/输入列，不独立挪动列边界"
            );
            assert_eq!(row.rect.height, grid.config.row_height);
        }
        assert!(grid.begin_edit_by_key("position", &mut EventCtx::default()));
        assert_eq!(
            grid.edit.as_ref().unwrap().input.config.variant,
            crate::InputVariant::Borderless
        );
        let mut ctx = UIRenderContext::new_headless(800, 600, Theme::light());
        ctx.text_renderer.insert_test_glyph(
            'X',
            crate::core::renderer::GlyphInfo {
                uv: [0.91, 0.92, 0.02, 0.02],
                offset_x: 0.0,
                offset_y: 0.0,
                width: 10.0,
                height: 12.0,
                is_color: false,
            },
        );
        Component::render(&mut grid, &mut ctx);
        assert!(
            ctx.text_renderer
                .data
                .vertices
                .iter()
                .any(|vertex| vertex.uv[0] >= 0.91
                    && vertex.uv[0] <= 0.93
                    && vertex.color == ctx.theme.colors.red_active),
            "活动数字编辑不能隐藏X轴标识"
        );
        for count in [2, 3, 4] {
            let field = value_rect(rows[0].field_rect.unwrap(), &grid.sections[0].items[0]);
            let axes = vector_axis_rects(field, count);
            for axis in &axes {
                assert_eq!(axis.y, axes[0].y);
                assert!(axis.x >= field.x && axis.right() <= field.right() + 0.001);
            }
            for pair in axes.windows(2) {
                assert!(pair[0].right() <= pair[1].x);
            }
        }
    }
}
