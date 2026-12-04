//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn state_stack_and_command_limit_are_deterministic() {
    let mut context = Canvas2DContext::new(2);
    context.set_global_alpha(0.5);
    context.save();
    context.translate(10.0, 20.0);
    assert!(context.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0)));
    assert!(context.restore());
    assert!(context.fill_text("hello", Point::new(0.0, 0.0)));
    assert!(!context.fill_rect(Rect::new(0.0, 0.0, 1.0, 1.0)));
    assert_eq!(context.stats().commands, 2);
    assert_eq!(context.stats().dropped_commands, 1);
}

#[test]
fn hit_regions_respect_current_transform() {
    let mut context = Canvas2DContext::default();
    context.translate(20.0, 10.0);
    context.rect(Rect::new(0.0, 0.0, 40.0, 20.0));
    context.add_hit_region("node", CanvasFillRule::NonZero);
    assert_eq!(context.hit_test(Point::new(30.0, 20.0)), Some("node"));
    assert_eq!(context.hit_test(Point::new(5.0, 5.0)), None);
}
