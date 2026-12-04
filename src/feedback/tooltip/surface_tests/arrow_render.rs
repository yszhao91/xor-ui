//! 沿真实Shape索引验证三角、接缝顺序和两条开放斜边；原Before与永久After同正文。
use super::*;
use std::ops::Range;

// 固定Right/28x40触发区、原8像素箭头和1像素重叠，独立于新增triangle方法。
pub(super) fn expected_right_triangle(popup: Rect) -> [[f32; 2]; 3] {
    [
        [80. + popup.x - 7., 100.],
        [80. + popup.x + 1., 96.],
        [80. + popup.x + 1., 104.],
    ]
}

pub(super) fn triangle_range(ctx: &UIRenderContext, expected: [[f32; 2]; 3]) -> Option<Range<u32>> {
    let count = ctx.shape_renderer.geometry_counts().1 as u32;
    (0..count.saturating_sub(2)).step_by(3).find_map(|start| {
        let points = ctx
            .shape_renderer
            .indexed_positions_for_test(start..start + 3)
            .collect::<Vec<_>>();
        points
            .iter()
            .zip(expected)
            .all(|(actual, target)| close(*actual, target))
            .then_some(start..start + 3)
    })
}

fn close(actual: [f32; 2], expected: [f32; 2]) -> bool {
    (actual[0] - expected[0]).abs() < 0.01 && (actual[1] - expected[1]).abs() < 0.01
}

fn cross(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f64 {
    (f64::from(b[0]) - f64::from(a[0])) * (f64::from(p[1]) - f64::from(a[1]))
        - (f64::from(b[1]) - f64::from(a[1])) * (f64::from(p[0]) - f64::from(a[0]))
}

#[test]
fn tooltip_pointer_uses_real_triangle_after_body_with_two_open_sides() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 1.25, 1.5, 2.] {
            let (mut ctx, mut tooltip) = ready(theme.clone(), scale);
            tooltip = tooltip.placement(TooltipPlacement::Right).size(28., 40.);
            tooltip.update_transform(&Transform2D::identity());
            Component::render(&mut tooltip, &mut ctx);
            assert_eq!(tooltip.resolved_popup().1, TooltipPlacement::Right);
            let popup = tooltip.tooltip_rect();
            assert!(popup.width > 100., "必须包含原字体实际正文");
            assert!(!ctx.text_renderer.data.vertices.is_empty());
            assert!(ctx.current_clip().is_none());
            let expected = expected_right_triangle(popup);
            let triangle = triangle_range(&ctx, expected);
            eprintln!(
                "TOOLTIP_POINTER_TRIANGLE scale={scale} actual_triangle={} original_popup={popup:?}",
                triangle.is_some()
            );
            let triangle = triangle.expect("原真实箭头必须是三个方向顶点，不能再画圆角方块");
            let count = ctx.shape_renderer.geometry_counts().1 as u32;
            assert_eq!(
                triangle,
                count - 15..count - 12,
                "正文先画，三角填充后覆盖基边接缝"
            );
            let sides = ctx
                .shape_renderer
                .indexed_positions_for_test(triangle.end..count)
                .collect::<Vec<_>>();
            assert_eq!(sides.len(), 12, "两条内部斜边带各6索引，不能补画基边");
            // 独立8x8 Right oracle：两条内移1直线的交点，不调用产品插值公式。
            let q = 5.0_f32.sqrt();
            let inner_tip = [expected[0][0] + q, 100.];
            let inner_first = [expected[1][0], 96. + q / 2.];
            let inner_second = [expected[2][0], 104. - q / 2.];
            let wanted = [
                expected[0],
                expected[1],
                inner_first,
                expected[0],
                inner_first,
                inner_tip,
                expected[0],
                inner_tip,
                inner_second,
                expected[0],
                inner_second,
                expected[2],
            ];
            assert!(
                sides
                    .iter()
                    .zip(wanted)
                    .all(|(actual, wanted)| close(*actual, wanted))
            );
            assert_eq!(
                ctx.shape_renderer
                    .indexed_colors_for_test(triangle.clone())
                    .collect::<Vec<_>>(),
                vec![
                    [
                        theme.colors.bg_popover[0],
                        theme.colors.bg_popover[1],
                        theme.colors.bg_popover[2],
                        1.
                    ];
                    3
                ]
            );
            assert_eq!(
                ctx.shape_renderer
                    .indexed_colors_for_test(triangle.end..count)
                    .collect::<Vec<_>>(),
                vec![theme.colors.border; 12]
            );
            for point in sides {
                for edge in 0..3 {
                    assert!(
                        cross(expected[edge], expected[(edge + 1) % 3], point) >= -0.001,
                        "边带不得越出原外三角：{point:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn tooltip_inward_border_stays_in_outer_triangle_at_four_sides_and_tiny_viewport() {
    for placement in [
        TooltipPlacement::Right,
        TooltipPlacement::Left,
        TooltipPlacement::Top,
        TooltipPlacement::Bottom,
    ] {
        for tiny in [false, true] {
            let (mut ctx, mut tooltip) = ready(crate::editor_light_theme(), 1.);
            tooltip = tooltip.placement(placement).position(0., 0.).size(28., 40.);
            // 只隔离原popup几何/绘制；Component::render会用ctx尺寸覆盖viewport。
            tooltip.viewport = tiny.then_some(Rect::new(0., 0., 2., 2.));
            tooltip.render_popup(&mut ctx);
            let (popup, resolved) = tooltip.resolved_popup();
            let arrow = tooltip.arrow_rect(popup);
            let outer = tooltip
                .arrow_triangle(popup, resolved)
                .unwrap()
                .map(|p| [p.x, p.y]);
            assert!(arrow.width > 0. && arrow.width.is_finite());
            assert_eq!(arrow.width < 5.0_f32.sqrt(), tiny);
            let count = ctx.shape_renderer.geometry_counts().1 as u32;
            let points = ctx
                .shape_renderer
                .indexed_positions_for_test(count - 15..count)
                .collect::<Vec<_>>();
            assert!(points[..3].iter().zip(outer).all(|(a, b)| close(*a, b)));
            for point in &points {
                assert!(point.iter().all(|v| v.is_finite()));
                assert!(arrow.contains(Point::new(point[0], point[1])));
                for edge in 0..3 {
                    assert!(cross(outer[edge], outer[(edge + 1) % 3], *point) >= -0.001);
                }
            }
            for triangle in points[3..].as_chunks::<3>().0 {
                assert!(
                    cross(triangle[0], triangle[1], triangle[2]) > 0.,
                    "小箭头边带也不得翻转：{triangle:?}"
                );
            }
            let inner_area = cross(points[8], points[5], points[11]);
            assert!(inner_area >= cross(outer[0], outer[1], outer[2]) * 0.24);
        }
    }
}
