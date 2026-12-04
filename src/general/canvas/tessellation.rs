//! Canvas 路径填充三角剖分。

use crate::core::Point;

use super::path::{CanvasFillRule, CanvasSubpath};

const EPSILON: f32 = 0.000_1;

#[derive(Debug, Clone, Copy)]
struct Edge {
    start: Point,
    end: Point,
    winding: i32,
}

impl Edge {
    fn x_at(self, y: f32) -> f32 {
        let ratio = (y - self.start.y) / (self.end.y - self.start.y);
        self.start.x + (self.end.x - self.start.x) * ratio
    }

    fn crosses(self, y: f32) -> bool {
        let min_y = self.start.y.min(self.end.y);
        let max_y = self.start.y.max(self.end.y);
        y > min_y && y < max_y
    }
}

#[derive(Debug, Clone, Copy)]
struct Crossing {
    edge: Edge,
    x: f32,
}

/// 按水平扫描带对全部子路径一起剖分。
///
/// 与逐轮廓 ear clipping 不同，该算法会在同一填充命令中合并轮廓，
/// 因而可以根据 EvenOdd 或 NonZero 规则保留真正的透明洞。
pub(crate) fn tessellate_fill(
    subpaths: &[CanvasSubpath],
    rule: CanvasFillRule,
) -> (Vec<Point>, Vec<u32>) {
    let edges = build_edges(subpaths);
    let mut levels = edges
        .iter()
        .flat_map(|edge| [edge.start.y, edge.end.y])
        .filter(|value| value.is_finite())
        .collect::<Vec<_>>();
    levels.sort_by(f32::total_cmp);
    levels.dedup_by(|left, right| (*left - *right).abs() <= EPSILON);

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for band in levels.windows(2) {
        let low = band[0];
        let high = band[1];
        if high - low <= EPSILON {
            continue;
        }
        let sample_y = (low + high) * 0.5;
        let mut crossings = edges
            .iter()
            .copied()
            .filter(|edge| edge.crosses(sample_y))
            .map(|edge| Crossing {
                edge,
                x: edge.x_at(sample_y),
            })
            .collect::<Vec<_>>();
        crossings.sort_by(|left, right| left.x.total_cmp(&right.x));

        match rule {
            CanvasFillRule::EvenOdd => {
                for pair in crossings.as_chunks::<2>().0 {
                    append_span(
                        &mut vertices,
                        &mut indices,
                        pair[0].edge,
                        pair[1].edge,
                        low,
                        high,
                    );
                }
            }
            CanvasFillRule::NonZero => {
                let mut winding = 0;
                let mut left = None;
                for crossing in crossings {
                    let previous = winding;
                    winding += crossing.edge.winding;
                    if previous == 0 && winding != 0 {
                        left = Some(crossing.edge);
                    } else if previous != 0
                        && winding == 0
                        && let Some(left) = left.take()
                    {
                        append_span(&mut vertices, &mut indices, left, crossing.edge, low, high);
                    }
                }
            }
        }
    }
    (vertices, indices)
}

fn build_edges(subpaths: &[CanvasSubpath]) -> Vec<Edge> {
    let mut edges = Vec::new();
    for subpath in subpaths {
        let points = deduplicate(&subpath.points);
        if points.len() < 3 {
            continue;
        }
        for (start, end) in points
            .iter()
            .copied()
            .zip(points.iter().copied().cycle().skip(1))
            .take(points.len())
        {
            if (start.y - end.y).abs() <= EPSILON {
                continue;
            }
            edges.push(Edge {
                start,
                end,
                winding: if start.y < end.y { 1 } else { -1 },
            });
        }
    }
    edges
}

fn append_span(
    vertices: &mut Vec<Point>,
    indices: &mut Vec<u32>,
    left: Edge,
    right: Edge,
    low: f32,
    high: f32,
) {
    let middle = (low + high) * 0.5;
    if right.x_at(middle) - left.x_at(middle) <= EPSILON {
        return;
    }
    let base = vertices.len() as u32;
    vertices.extend_from_slice(&[
        Point::new(left.x_at(low), low),
        Point::new(right.x_at(low), low),
        Point::new(right.x_at(high), high),
        Point::new(left.x_at(high), high),
    ]);
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub(crate) fn deduplicate(points: &[Point]) -> Vec<Point> {
    let mut output = Vec::with_capacity(points.len());
    for point in points.iter().copied() {
        if output.last().is_none_or(|previous: &Point| {
            (previous.x - point.x).abs() > 0.001 || (previous.y - point.y).abs() > 0.001
        }) {
            output.push(point);
        }
    }
    if output.len() > 1 {
        let first = output[0];
        let last = output[output.len() - 1];
        if (first.x - last.x).abs() <= 0.001 && (first.y - last.y).abs() <= 0.001 {
            output.pop();
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concave_polygon_is_triangulated() {
        let paths = [CanvasSubpath {
            points: vec![
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(50.0, 40.0),
                Point::new(100.0, 100.0),
                Point::new(0.0, 100.0),
            ],
            closed: true,
        }];
        let (vertices, indices) = tessellate_fill(&paths, CanvasFillRule::NonZero);
        assert!(!vertices.is_empty());
        assert!(!indices.is_empty());
    }

    #[test]
    fn even_odd_rule_preserves_nested_hole() {
        let paths = nested_squares(false);
        let (vertices, indices) = tessellate_fill(&paths, CanvasFillRule::EvenOdd);
        assert!((mesh_area(&vertices, &indices) - 8_400.0).abs() < 0.1);
    }

    #[test]
    fn non_zero_rule_uses_contour_direction() {
        let same_direction = nested_squares(false);
        let (vertices, indices) = tessellate_fill(&same_direction, CanvasFillRule::NonZero);
        assert!((mesh_area(&vertices, &indices) - 10_000.0).abs() < 0.1);

        let opposite_direction = nested_squares(true);
        let (vertices, indices) = tessellate_fill(&opposite_direction, CanvasFillRule::NonZero);
        assert!((mesh_area(&vertices, &indices) - 8_400.0).abs() < 0.1);
    }

    fn nested_squares(reverse_inner: bool) -> Vec<CanvasSubpath> {
        let mut inner = vec![
            Point::new(30.0, 30.0),
            Point::new(70.0, 30.0),
            Point::new(70.0, 70.0),
            Point::new(30.0, 70.0),
        ];
        if reverse_inner {
            inner.reverse();
        }
        vec![
            CanvasSubpath {
                points: vec![
                    Point::new(0.0, 0.0),
                    Point::new(100.0, 0.0),
                    Point::new(100.0, 100.0),
                    Point::new(0.0, 100.0),
                ],
                closed: true,
            },
            CanvasSubpath {
                points: inner,
                closed: true,
            },
        ]
    }

    fn mesh_area(vertices: &[Point], indices: &[u32]) -> f32 {
        indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|triangle| {
                let a = vertices[triangle[0] as usize];
                let b = vertices[triangle[1] as usize];
                let c = vertices[triangle[2] as usize];
                ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5
            })
            .sum()
    }
}
