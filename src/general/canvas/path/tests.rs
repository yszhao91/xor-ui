//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn path_curves_are_flattened_and_hit_testable() {
    let mut path = CanvasPath::new();
    path.move_to(0.0, 0.0);
    path.bezier_curve_to(
        Point::new(0.0, 100.0),
        Point::new(100.0, 100.0),
        Point::new(100.0, 0.0),
    );
    path.line_to(0.0, 0.0);
    path.close_path();
    assert!(path.subpaths()[0].points.len() > 8);
    assert!(path.contains(
        Point::new(50.0, 40.0),
        Transform2D::identity(),
        CanvasFillRule::NonZero
    ));
}

#[test]
fn full_circle_produces_closed_geometry_when_requested() {
    let mut path = CanvasPath::new();
    path.arc(Point::new(20.0, 20.0), 10.0, 0.0, TAU, false);
    path.close_path();
    assert!(path.subpaths()[0].points.len() >= 9);
    assert!(path.contains(
        Point::new(20.0, 20.0),
        Transform2D::identity(),
        CanvasFillRule::EvenOdd
    ));
}

#[test]
fn ellipse_rotation_changes_bounds() {
    let mut path = CanvasPath::new();
    path.ellipse(
        Point::new(0.0, 0.0),
        20.0,
        5.0,
        std::f32::consts::PI / 4.0,
        0.0,
        TAU,
        false,
    );
    let bounds = path.bounds(Transform2D::identity()).expect("bounds");
    assert!(bounds.height > 10.0);
}
