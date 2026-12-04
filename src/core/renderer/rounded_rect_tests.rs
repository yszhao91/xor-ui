//! 圆角填充的切线、边界、有效三角剖分和退化合同。
use super::*;

#[test]
fn rounded_fill_contains_complete_arcs_and_four_axis_aligned_tangent_edges() {
    for radius in [1.0, 4.0, 8.0, 16.0, 32.0] {
        let mut shapes = ShapeRenderer::new();
        shapes.add_rounded_rect(10.0, 20.0, 120.0, 80.0, radius, [1.0; 4]);
        let expected = [
            ([10.0 + radius, 20.0], [130.0 - radius, 20.0]),
            ([130.0, 20.0 + radius], [130.0, 100.0 - radius]),
            ([130.0 - radius, 100.0], [10.0 + radius, 100.0]),
            ([10.0, 100.0 - radius], [10.0, 20.0 + radius]),
        ];
        let contour = &shapes.vertices[1..];
        for (start, end) in expected {
            assert!(
                contour
                    .iter()
                    .zip(contour.iter().cycle().skip(1))
                    .take(contour.len())
                    .any(|(a, b)| a.position == start && b.position == end),
                "missing straight edge {start:?}→{end:?}"
            );
        }
        assert_eq!(shapes.indices.len(), contour.len() * 3);
        for vertex in &shapes.vertices {
            let [x, y] = vertex.position;
            assert!((10.0..=130.0).contains(&x) && (20.0..=100.0).contains(&y));
            assert!(
                vertex
                    .uv
                    .iter()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
            );
        }
        for triangle in shapes.indices.as_chunks::<3>().0 {
            let a = shapes.vertices[triangle[0] as usize].position;
            let b = shapes.vertices[triangle[1] as usize].position;
            let c = shapes.vertices[triangle[2] as usize].position;
            assert!((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0);
        }
    }
}

#[test]
fn rounded_fill_rejects_invalid_size_and_degenerates_radius_to_rectangle_or_pill() {
    let mut shapes = ShapeRenderer::new();
    for (w, h) in [
        (0.0, 8.0),
        (-1.0, 8.0),
        (8.0, 0.0),
        (8.0, f32::NAN),
        (f32::INFINITY, 8.0),
    ] {
        shapes.add_rounded_rect(0.0, 0.0, w, h, 2.0, [1.0; 4]);
    }
    assert!(shapes.vertices.is_empty() && shapes.indices.is_empty());
    assert!(shapes.debug_fill_rects().is_empty());
    for radius in [0.0, -4.0, f32::NAN] {
        shapes.clear();
        shapes.add_rounded_rect(0.0, 0.0, 40.0, 8.0, radius, [1.0; 4]);
        assert_eq!(shapes.vertices.len(), 4);
        assert_eq!(shapes.indices.len(), 6);
    }
    for radius in [400.0, f32::INFINITY] {
        shapes.clear();
        shapes.add_rounded_rect(0.0, 0.0, 40.0, 8.0, radius, [1.0; 4]);
        assert!(
            shapes
                .vertices
                .iter()
                .all(|v| (0.0..=40.0).contains(&v.position[0])
                    && (0.0..=8.0).contains(&v.position[1]))
        );
        assert!(shapes.vertices.iter().any(|v| v.position == [4.0, 0.0]));
        assert!(shapes.vertices.iter().any(|v| v.position == [36.0, 0.0]));
        assert_eq!(shapes.debug_fill_rects().len(), 1);
    }
}
