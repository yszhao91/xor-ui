//! 原PropertyGrid实际字形顶点合同：长正文、逐轴边界、编辑、滚动与父变换。
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::core::{EventCtx, Theme, Transform2D};

fn context(scale: f32) -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(800, 600, scale, Theme::light());
    // 不同图集区标识正文所属单元格；故意大于字符advance以覆盖字形边缘越界。
    for (tag, letters) in ["A", "B", "01", "2", "3", "X", "Y", "Z", "…"]
        .iter()
        .enumerate()
    {
        for character in letters.chars() {
            ctx.text_renderer.insert_test_glyph(
                character,
                GlyphInfo {
                    uv: [tag as f32 * 0.1 + 0.01, 0.1, 0.03, 0.03],
                    offset_x: 0.0,
                    offset_y: 0.0,
                    width: 40.0,
                    height: 30.0,
                    is_color: false,
                },
            );
        }
    }
    ctx
}

fn text_regions(grid: &PropertyGrid) -> Vec<Vec<Rect>> {
    let mut regions = vec![Vec::new(); 9];
    for row in grid.rows() {
        let PropertyGridTarget::Item(section, index) = row.target else {
            continue;
        };
        let item = &grid.sections[section].items[index];
        let label = content_rect(row.label_rect.unwrap(), 8.0, 6.0);
        regions[1].push(label);
        regions[8].push(label);
        let field = value_rect(row.field_rect.unwrap(), item);
        match index {
            0 => regions[0].push(content_rect(field, 8.0, 8.0)),
            1 => regions[2].push(content_rect(field, 8.0, 8.0)),
            2 => {
                for (axis, rect) in vector_axis_rects(field, 3).into_iter().enumerate() {
                    let (label, value) = axis_text_rects(rect);
                    regions[axis + 5].push(label);
                    regions[axis + 2].push(value);
                    // 标签与数值都可显示省略号，但字形仍只能落在各自正文区域。
                    regions[8].push(value);
                }
            }
            _ => unreachable!(),
        }
    }
    for group in &mut regions {
        for rect in group {
            *rect = grid.transform.local_rect_to_world(*rect);
        }
    }
    regions
}

fn inside(rect: Rect, x: f32, y: f32) -> bool {
    x >= rect.x - 0.001
        && x <= rect.right() + 0.001
        && y >= rect.y - 0.001
        && y <= rect.bottom() + 0.001
}

fn assert_glyph_boundaries(ctx: &UIRenderContext, grid: &PropertyGrid, outer: Rect) {
    let regions = text_regions(grid);
    let bounds = grid.transform.local_rect_to_world(grid.local_bounds());
    let vertices = &ctx.text_renderer.data.vertices;
    assert!(!vertices.is_empty(), "必须检查实际输出字形而非空渲染");
    let mut seen = [false; 9];
    for quad in vertices.as_chunks::<4>().0 {
        let tag = (((quad[0].uv[0] + quad[2].uv[0]) * 0.5) * 10.0).floor() as usize;
        assert!(tag < regions.len(), "未识别的字形图集区");
        seen[tag] = true;
        for vertex in quad {
            let [x, y] = vertex.position;
            assert!(
                inside(bounds, x, y) && inside(outer, x, y),
                "字形必须同时受Grid及父裁剪约束"
            );
            assert!(
                regions[tag].iter().any(|rect| inside(*rect, x, y)),
                "类别{tag}正文进入邻单元格/动作区: ({x}, {y}), {:?}",
                regions[tag]
            );
        }
    }
    assert!(
        seen[0] && seen[1] && seen[2],
        "长标量、长标签和超长数值必须确实输出"
    );
    assert!(
        seen[3] && seen[4],
        "Y/Z正文必须保留，不能通过隐藏相邻轴通过合同"
    );
}

#[test]
fn property_grid_long_text_glyphs_stay_in_own_cells_and_nested_edit_clip() {
    for width in [224.0, 480.0] {
        for scale in [1.0, 1.5] {
            let label = "B".repeat(150);
            let value = "A".repeat(180);
            let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
                "values",
                "",
                vec![
                    PropertyGridItem::text("text", &label, ""),
                    PropertyGridItem::number("number", &label, 0.0),
                    PropertyGridItem::vector("vector", &label, [0.0; 3]),
                ],
            )])
            .size(width, 184.0)
            .position(23.0, 17.0);
            grid.set_value("text", PropertyGridValue::Text(value.clone()));
            grid.set_value("number", PropertyGridValue::Number(1_111_111_111_111_111.0));
            grid.set_value(
                "vector",
                PropertyGridValue::Vector(vec![1_111_111_111_111_111.0, 22.0, 33.0]),
            );
            grid.set_scroll_offset(24.0);
            grid.update_transform(&Transform2D::translate(7.0, 11.0));
            let outer = Rect::new(34.0, 32.0, width - 8.0, 180.0);
            let mut ctx = context(scale);
            ctx.push_clip(outer);
            ctx.push_transform(7.0, 11.0);
            Component::render(&mut grid, &mut ctx);
            assert_glyph_boundaries(&ctx, &grid, outer);
            assert_eq!(ctx.current_clip(), Some(outer), "局部正文裁剪必须平衡弹栈");

            assert!(grid.begin_edit_by_key("vector", &mut EventCtx::default()));
            assert_eq!(
                grid.edit.as_ref().unwrap().input.value(),
                format_number(1_111_111_111_111_111.0)
            );
            ctx.text_renderer.clear();
            Component::render(&mut grid, &mut ctx);
            assert_glyph_boundaries(&ctx, &grid, outer);
            assert_eq!(grid.value("text"), Some(&PropertyGridValue::Text(value)));
            assert_eq!(
                grid.value("number"),
                Some(&PropertyGridValue::Number(1_111_111_111_111_111.0))
            );
            assert_eq!(
                grid.value("vector"),
                Some(&PropertyGridValue::Vector(vec![
                    1_111_111_111_111_111.0,
                    22.0,
                    33.0
                ]))
            );
            assert_eq!(ctx.current_clip(), Some(outer));
            ctx.pop_transform();
            ctx.pop_clip();
            assert!(ctx.current_clip().is_none());
        }
    }
}
