//! 已知几何、独立半整数点集合oracle和原UIRenderContext消费者；不镜像max/min内核。
use super::{Point, Rect};
use crate::{Theme, UIRenderContext};

fn translated(rect: Rect, dx: f32, dy: f32) -> Rect {
    Rect::new(rect.x + dx, rect.y + dy, rect.width, rect.height)
}

#[test]
fn rect_intersection_known_oracle_preserves_zero_area_origin_and_negative_coordinates() {
    for (a, b, expected) in [
        (
            Rect::new(0., 0., 10., 10.),
            Rect::new(4., 3., 8., 5.),
            Rect::new(4., 3., 6., 5.),
        ),
        (
            Rect::new(-5., -5., 10., 10.),
            Rect::new(-2., -3., 1., 2.),
            Rect::new(-2., -3., 1., 2.),
        ),
        (
            Rect::new(0., 0., 2., 2.),
            Rect::new(5., 4., 1., 1.),
            Rect::new(5., 4., 0., 0.),
        ),
        (
            Rect::new(0., 0., 2., 3.),
            Rect::new(2., 1., 3., 1.),
            Rect::new(2., 1., 0., 1.),
        ),
        (
            Rect::new(0., 0., 2., 2.),
            Rect::new(2., 2., 3., 3.),
            Rect::new(2., 2., 0., 0.),
        ),
        (
            Rect::new(-2., -3., 0., 4.),
            Rect::new(-5., -5., 10., 10.),
            Rect::new(-2., -3., 0., 4.),
        ),
    ] {
        assert_eq!(a.intersection(b), expected);
        assert_eq!(b.intersection(a), expected);
    }
}

#[test]
fn rect_intersection_independent_membership_commutativity_idempotence_and_translation() {
    let probes = [
        Rect::new(-3., -1., 4., 2.),
        Rect::new(1., 0., 2., 4.),
        Rect::new(4., 4., 1., 1.),
    ];
    for x in [-2., 0., 2.] {
        for y in [-2., 0., 2.] {
            for width in 0..=3 {
                for height in 0..=3 {
                    let a = Rect::new(x, y, width as f32, height as f32);
                    assert_eq!(a.intersection(a), a);
                    for b in probes {
                        let actual = a.intersection(b);
                        assert_eq!(actual, b.intersection(a));
                        assert!(actual.width >= 0.0 && actual.height >= 0.0);
                        assert_eq!(
                            translated(a, -7., 11.).intersection(translated(b, -7., 11.)),
                            translated(actual, -7., 11.)
                        );
                        // 全部边界为整数；半整数点不落在零面积边界上。
                        // 用两个输入的成员关系求集合交，不再实现矩形端点max/min。
                        for px in -4..=5 {
                            for py in -4..=5 {
                                let point = Point::new(px as f32 + 0.5, py as f32 + 0.5);
                                assert_eq!(
                                    actual.contains(point),
                                    a.contains(point) && b.contains(point),
                                    "{a:?} {b:?} {point:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn rect_intersection_original_clip_consumer_preserves_world_space_empty_and_restore() {
    let mut ctx = UIRenderContext::new_headless(400, 300, Theme::dark());
    ctx.push_transform(10.0, 20.0);
    ctx.push_clip(Rect::new(-2., -3., 8., 8.));
    assert_eq!(ctx.current_clip(), Some(Rect::new(8., 17., 8., 8.)));
    ctx.push_clip(Rect::new(2., 1., 8., 8.));
    assert_eq!(ctx.current_clip(), Some(Rect::new(12., 21., 4., 4.)));
    ctx.pop_clip();
    assert_eq!(ctx.current_clip(), Some(Rect::new(8., 17., 8., 8.)));
    ctx.push_clip(Rect::new(20., 20., 1., 1.));
    assert_eq!(ctx.current_clip(), Some(Rect::new(30., 40., 0., 0.)));
    assert!(ctx.is_rect_clipped(Rect::new(30., 40., 1., 1.)));
    ctx.pop_clip();
    ctx.pop_clip();
    ctx.pop_transform();
    assert!(ctx.current_clip().is_none());
}
