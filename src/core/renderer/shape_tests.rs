//! 原渲染器的shape tests职责，保持原数据与算法合同。

use super::*;

#[test]
fn fill_rects_outside_active_clip_are_skipped() {
    let mut ctx = UIRenderContext::new_headless(200, 120, Theme::light());

    ctx.push_clip(Rect::new(20.0, 20.0, 80.0, 60.0));
    ctx.fill_rounded_rect(
        Rect::new(150.0, 20.0, 30.0, 30.0),
        30.0,
        30.0,
        0.0,
        [1.0, 0.0, 0.0, 1.0],
    );
    ctx.fill_rounded_rect(
        Rect::new(40.0, 40.0, 30.0, 30.0),
        30.0,
        30.0,
        0.0,
        [0.0, 1.0, 0.0, 1.0],
    );
    ctx.pop_clip();

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert_eq!(fills.len(), 1);
    assert!((fills[0].rect.x - 40.0).abs() <= 0.01);
    assert!((fills[0].rect.y - 40.0).abs() <= 0.01);
    assert!((fills[0].rect.width - 30.0).abs() <= 0.01);
    assert!((fills[0].rect.height - 30.0).abs() <= 0.01);
    assert_eq!(fills[0].color, [0.0, 1.0, 0.0, 1.0]);
}

#[test]
fn rounded_stroke_contains_continuous_straight_edges() {
    let mut ctx = UIRenderContext::new_headless(200, 120, Theme::light());

    ctx.stroke_rounded_rect(
        Rect::new(10.0, 12.0, 120.0, 48.0),
        8.0,
        2.0,
        [0.2, 0.6, 1.0, 1.0],
        None,
    );

    let vertices = &ctx.shape_renderer.vertices;
    assert!(
        vertices
            .iter()
            .any(|vertex| vertex.position == [18.0, 12.0]),
        "圆角描边必须包含上侧直边起点"
    );
    assert!(
        vertices
            .iter()
            .any(|vertex| vertex.position == [130.0, 20.0]),
        "圆角描边必须包含右侧直边外沿"
    );
    assert_eq!(vertices.len(), 4 * 8 * 4 + 4 * 4);
}

#[test]
fn rounded_stroke_skips_straight_edges_fully_outside_clip() {
    let mut ctx = UIRenderContext::new_headless(200, 120, Theme::light());

    ctx.push_clip(Rect::new(0.0, 0.0, 100.0, 50.0));
    ctx.stroke_rounded_rect(
        Rect::new(10.0, 40.0, 80.0, 80.0),
        8.0,
        1.0,
        [0.2, 0.6, 1.0, 1.0],
        None,
    );
    ctx.pop_clip();

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.iter().all(|entry| entry.rect.y < 50.0),
        "完全位于裁剪区外的圆角描边直边不得进入渲染列表：{fills:?}"
    );
}

#[test]
fn empty_nested_clip_rejects_all_geometry() {
    let mut ctx = UIRenderContext::new_headless(200, 120, Theme::light());

    ctx.push_clip(Rect::new(0.0, 0.0, 100.0, 60.0));
    ctx.push_clip(Rect::new(20.0, 80.0, 40.0, 20.0));
    ctx.fill_rounded_rect(
        Rect::new(20.0, 80.0, 40.0, 20.0),
        40.0,
        20.0,
        0.0,
        [1.0, 0.0, 0.0, 1.0],
    );
    ctx.pop_clip();
    ctx.pop_clip();

    assert!(ctx.shape_renderer.vertices.is_empty());
}

#[test]
fn draw_line_applies_transform_and_respects_clip() {
    let mut ctx = UIRenderContext::new_headless(120, 80, Theme::light());

    ctx.push_transform(5.0, 7.0);
    ctx.draw_line(
        Point::new(0.0, 0.0),
        Point::new(10.0, 0.0),
        2.0,
        [1.0, 0.0, 0.0, 1.0],
    );
    ctx.pop_transform();

    assert_eq!(ctx.shape_renderer.vertices.len(), 4);
    assert_eq!(ctx.shape_renderer.vertices[0].position, [5.0, 8.0]);
    assert_eq!(ctx.shape_renderer.vertices[2].position, [15.0, 8.0]);
    assert_eq!(ctx.shape_renderer.vertices[3].position, [15.0, 6.0]);

    ctx.push_clip(Rect::new(80.0, 60.0, 10.0, 10.0));
    ctx.draw_line(
        Point::new(0.0, 0.0),
        Point::new(10.0, 0.0),
        2.0,
        [0.0, 1.0, 0.0, 1.0],
    );
    ctx.pop_clip();

    assert_eq!(ctx.shape_renderer.vertices.len(), 4);
}
