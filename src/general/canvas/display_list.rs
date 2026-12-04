//! Canvas 2D 显示列表重放。

use std::f32::consts::TAU;

use crate::core::{Point, Rect, Transform2D, UIRenderContext};

use super::context_2d::{CanvasCommand, CanvasDrawState, CanvasLineCap, CanvasLineJoin};
use super::paint::CanvasPaint;
use super::path::{CanvasFillRule, CanvasSubpath};
use super::tessellation::{deduplicate, tessellate_fill};

pub(crate) fn render_display_list(ctx: &mut UIRenderContext, commands: &[CanvasCommand]) {
    for command in commands {
        match command {
            CanvasCommand::FillPath { path, state, rule } => {
                with_clip(ctx, state, |ctx| {
                    draw_filled_path(ctx, path.subpaths(), state, *rule);
                });
            }
            CanvasCommand::StrokePath { path, state } => {
                with_clip(ctx, state, |ctx| {
                    for subpath in path.subpaths() {
                        draw_stroked_path(ctx, &subpath.points, subpath.closed, state);
                    }
                });
            }
            CanvasCommand::FillText {
                text,
                position,
                state,
            } => with_clip(ctx, state, |ctx| {
                let point = transform_point(*position, state.transform);
                let scale = transform_scale(state.transform);
                ctx.draw_text(
                    text,
                    point,
                    state.text_align,
                    state.text_baseline,
                    state.fill.color_at(*position, state.global_alpha),
                    state.font_size * scale,
                );
            }),
            CanvasCommand::DrawImage {
                handle,
                rect,
                tint,
                state,
            } => with_clip(ctx, state, |ctx| {
                let mut tint = *tint;
                tint[3] *= state.global_alpha;
                ctx.draw_image(*handle, transform_rect_bounds(*rect, state.transform), tint);
            }),
        }
    }
}

fn with_clip(
    ctx: &mut UIRenderContext,
    state: &CanvasDrawState,
    draw: impl FnOnce(&mut UIRenderContext),
) {
    if let Some(clip) = state.clip_rect {
        ctx.push_clip(clip);
        draw(ctx);
        ctx.pop_clip();
    } else {
        draw(ctx);
    }
}

fn draw_filled_path(
    ctx: &mut UIRenderContext,
    subpaths: &[CanvasSubpath],
    state: &CanvasDrawState,
    rule: CanvasFillRule,
) {
    let (points, indices) = tessellate_fill(subpaths, rule);
    if indices.is_empty() {
        return;
    }
    let vertices = points
        .iter()
        .map(|point| {
            (
                transform_point(*point, state.transform),
                state.fill.color_at(*point, state.global_alpha),
            )
        })
        .collect::<Vec<_>>();
    ctx.fill_colored_mesh(&vertices, &indices);
}

fn draw_stroked_path(
    ctx: &mut UIRenderContext,
    points: &[Point],
    closed: bool,
    state: &CanvasDrawState,
) {
    let points = deduplicate(points);
    if points.len() < 2 || state.line_width <= 0.0 {
        return;
    }
    let scale = transform_scale(state.transform);
    let width = state.line_width * scale;
    let segment_count = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    for index in 0..segment_count {
        let start = points[index];
        let end = points[(index + 1) % points.len()];
        let (start, end) = if !closed && state.line_cap == CanvasLineCap::Square {
            square_cap_segment(start, end, state.line_width, index, segment_count)
        } else {
            (start, end)
        };
        let midpoint = Point::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5);
        ctx.draw_line(
            transform_point(start, state.transform),
            transform_point(end, state.transform),
            width,
            state.stroke.color_at(midpoint, state.global_alpha),
        );
    }

    if state.line_join == CanvasLineJoin::Round {
        for point in points
            .iter()
            .copied()
            .skip(1)
            .take(points.len().saturating_sub(2))
        {
            draw_disc(ctx, point, state.line_width * 0.5, &state.stroke, state);
        }
    }
    if !closed && state.line_cap == CanvasLineCap::Round {
        draw_disc(ctx, points[0], state.line_width * 0.5, &state.stroke, state);
        draw_disc(
            ctx,
            points[points.len() - 1],
            state.line_width * 0.5,
            &state.stroke,
            state,
        );
    }
}

fn draw_disc(
    ctx: &mut UIRenderContext,
    center: Point,
    radius: f32,
    paint: &CanvasPaint,
    state: &CanvasDrawState,
) {
    const SEGMENTS: usize = 18;
    let mut raw_points = Vec::with_capacity(SEGMENTS + 1);
    raw_points.push(center);
    for index in 0..SEGMENTS {
        let angle = index as f32 / SEGMENTS as f32 * TAU;
        raw_points.push(Point::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        ));
    }
    let vertices = raw_points
        .iter()
        .map(|point| {
            (
                transform_point(*point, state.transform),
                paint.color_at(*point, state.global_alpha),
            )
        })
        .collect::<Vec<_>>();
    let mut indices = Vec::with_capacity(SEGMENTS * 3);
    for index in 0..SEGMENTS {
        indices.extend_from_slice(&[0, index as u32 + 1, ((index + 1) % SEGMENTS) as u32 + 1]);
    }
    ctx.fill_colored_mesh(&vertices, &indices);
}

fn square_cap_segment(
    mut start: Point,
    mut end: Point,
    line_width: f32,
    index: usize,
    segment_count: usize,
) -> (Point, Point) {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= f32::EPSILON {
        return (start, end);
    }
    let extension_x = dx / length * line_width * 0.5;
    let extension_y = dy / length * line_width * 0.5;
    if index == 0 {
        start.x -= extension_x;
        start.y -= extension_y;
    }
    if index + 1 == segment_count {
        end.x += extension_x;
        end.y += extension_y;
    }
    (start, end)
}

fn transform_point(point: Point, transform: Transform2D) -> Point {
    let (x, y) = transform.transform_point(point.x, point.y);
    Point::new(x, y)
}

fn transform_scale(transform: Transform2D) -> f32 {
    let x_scale = (transform.m11 * transform.m11 + transform.m21 * transform.m21).sqrt();
    let y_scale = (transform.m12 * transform.m12 + transform.m22 * transform.m22).sqrt();
    ((x_scale + y_scale) * 0.5).max(0.001)
}

fn transform_rect_bounds(rect: Rect, transform: Transform2D) -> Rect {
    let corners = [
        transform_point(Point::new(rect.x, rect.y), transform),
        transform_point(Point::new(rect.right(), rect.y), transform),
        transform_point(Point::new(rect.right(), rect.bottom()), transform),
        transform_point(Point::new(rect.x, rect.bottom()), transform),
    ];
    let min_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::INFINITY, f32::min);
    let max_x = corners
        .iter()
        .map(|point| point.x)
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::INFINITY, f32::min);
    let max_y = corners
        .iter()
        .map(|point| point.y)
        .fold(f32::NEG_INFINITY, f32::max);
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}
