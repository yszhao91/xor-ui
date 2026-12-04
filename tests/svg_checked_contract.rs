//! 兼容 bool/Option 与可认证 checked 的原 UI 数学边界。
use xor_ui::{
    Canvas2DContext, CanvasFillRule, CanvasPath, CanvasPathQueryError, Point, Transform2D,
};
fn path() -> CanvasPath {
    let mut path = CanvasPath::new();
    path.move_to(0.0, 0.0);
    path.line_to(10.0, 0.0);
    path.line_to(10.0, 10.0);
    path.line_to(0.0, 10.0);
    path
}
#[test]
fn svg_checked_invalid_input_does_not_pretend_to_be_certified_outside() {
    let path = path();
    let rule = CanvasFillRule::NonZero;
    assert_eq!(
        path.contains_checked(Point::new(f32::NAN, 0.0), Transform2D::identity(), rule),
        Err(CanvasPathQueryError::NonFiniteInput)
    );
    assert_eq!(
        path.contains_checked(Point::new(1.0, 1.0), Transform2D::scale(0.0, 1.0), rule),
        Err(CanvasPathQueryError::NonInvertibleTransform)
    );
    assert!(!path.contains(Point::new(f32::NAN, 0.0), Transform2D::identity(), rule));
    let context = Canvas2DContext::default();
    assert_eq!(
        context.hit_test_checked(Point::new(f32::NAN, 0.0)),
        Err(CanvasPathQueryError::NonFiniteInput)
    );
    assert_eq!(context.hit_test(Point::new(f32::NAN, 0.0)), None);
}
#[test]
fn svg_checked_translated_reflected_path_keeps_same_original_geometry() {
    let path = path();
    let original = path.clone();
    let transform = Transform2D::translate(40.0, 30.0) * Transform2D::scale(-2.0, 3.0);
    for rule in [CanvasFillRule::NonZero, CanvasFillRule::EvenOdd] {
        let (x, y) = transform.transform_point(5.0, 5.0);
        assert_eq!(
            path.contains_checked(Point::new(x, y), transform, rule),
            Ok(true)
        );
        let (x, y) = transform.transform_point(11.0, 5.0);
        assert_eq!(
            path.contains_checked(Point::new(x, y), transform, rule),
            Ok(false)
        );
    }
    assert_eq!(path, original);
}
#[test]
fn svg_checked_region_replacement_keeps_original_priority_and_refuses_bad_top_geometry() {
    let mut context = Canvas2DContext::default();
    context.rect(xor_ui::Rect::new(0.0, 0.0, 10.0, 10.0));
    context.add_hit_region("original", CanvasFillRule::NonZero);
    context.add_hit_region("original", CanvasFillRule::EvenOdd);
    assert_eq!(context.stats().hit_regions, 1);
    assert_eq!(
        context.hit_test_checked(Point::new(5.0, 5.0)),
        Ok(Some("original"))
    );
    context.set_transform(Transform2D::scale(0.0, 1.0));
    context.add_hit_region("invalid-top", CanvasFillRule::NonZero);
    assert_eq!(
        context.hit_test_checked(Point::new(5.0, 5.0)),
        Err(CanvasPathQueryError::NonInvertibleTransform)
    );
    assert_eq!(
        context.hit_test(Point::new(5.0, 5.0)),
        Some("original"),
        "旧Option保留跳过无效区域后的原优先级；认证入口已明确返回Err"
    );
}
