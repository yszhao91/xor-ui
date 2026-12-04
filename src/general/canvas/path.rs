//! Canvas 二维路径与命中测试。

use std::f32::consts::TAU;

use crate::core::{Point, Rect, Transform2D};

mod hit_test;
pub use hit_test::CanvasPathQueryError;

/// 路径填充规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasFillRule {
    #[default]
    NonZero,
    EvenOdd,
}

/// 一条已经离散化的子路径。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CanvasSubpath {
    pub points: Vec<Point>,
    pub closed: bool,
}

/// Canvas 路径。
///
/// 曲线在录制阶段按误差容限离散化，因此命令列表可以跨平台确定性重放，
/// 并避免在每帧重复计算曲线采样。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CanvasPath {
    subpaths: Vec<CanvasSubpath>,
    curve_tolerance: f32,
}

impl CanvasPath {
    pub fn new() -> Self {
        Self {
            subpaths: Vec::new(),
            curve_tolerance: 0.35,
        }
    }

    pub fn with_curve_tolerance(mut self, tolerance: f32) -> Self {
        self.curve_tolerance = tolerance.clamp(0.05, 4.0);
        self
    }

    pub fn subpaths(&self) -> &[CanvasSubpath] {
        &self.subpaths
    }

    pub fn clear(&mut self) {
        self.subpaths.clear();
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        self.subpaths.push(CanvasSubpath {
            points: vec![Point::new(x, y)],
            closed: false,
        });
    }

    pub fn line_to(&mut self, x: f32, y: f32) {
        if self.subpaths.is_empty() {
            self.move_to(x, y);
            return;
        }
        self.subpaths
            .last_mut()
            .expect("subpath checked")
            .points
            .push(Point::new(x, y));
    }

    pub fn close_path(&mut self) {
        if let Some(subpath) = self.subpaths.last_mut() {
            subpath.closed = true;
        }
    }

    pub fn rect(&mut self, rect: Rect) {
        self.move_to(rect.x, rect.y);
        self.line_to(rect.right(), rect.y);
        self.line_to(rect.right(), rect.bottom());
        self.line_to(rect.x, rect.bottom());
        self.close_path();
    }

    pub fn quadratic_curve_to(&mut self, control: Point, end: Point) {
        let Some(start) = self.current_point() else {
            self.move_to(end.x, end.y);
            return;
        };
        let segments = curve_segments(
            distance(start, control) + distance(control, end),
            self.curve_tolerance,
        );
        for index in 1..=segments {
            let t = index as f32 / segments as f32;
            let one_minus_t = 1.0 - t;
            self.line_to(
                one_minus_t * one_minus_t * start.x
                    + 2.0 * one_minus_t * t * control.x
                    + t * t * end.x,
                one_minus_t * one_minus_t * start.y
                    + 2.0 * one_minus_t * t * control.y
                    + t * t * end.y,
            );
        }
    }

    pub fn bezier_curve_to(&mut self, control1: Point, control2: Point, end: Point) {
        let Some(start) = self.current_point() else {
            self.move_to(end.x, end.y);
            return;
        };
        let length =
            distance(start, control1) + distance(control1, control2) + distance(control2, end);
        let segments = curve_segments(length, self.curve_tolerance);
        for index in 1..=segments {
            let t = index as f32 / segments as f32;
            let one_minus_t = 1.0 - t;
            self.line_to(
                one_minus_t.powi(3) * start.x
                    + 3.0 * one_minus_t.powi(2) * t * control1.x
                    + 3.0 * one_minus_t * t * t * control2.x
                    + t.powi(3) * end.x,
                one_minus_t.powi(3) * start.y
                    + 3.0 * one_minus_t.powi(2) * t * control1.y
                    + 3.0 * one_minus_t * t * t * control2.y
                    + t.powi(3) * end.y,
            );
        }
    }

    pub fn arc(
        &mut self,
        center: Point,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    ) {
        self.ellipse(
            center,
            radius,
            radius,
            0.0,
            start_angle,
            end_angle,
            counter_clockwise,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(
        &mut self,
        center: Point,
        radius_x: f32,
        radius_y: f32,
        rotation: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    ) {
        let radius_x = radius_x.abs();
        let radius_y = radius_y.abs();
        if radius_x <= f32::EPSILON || radius_y <= f32::EPSILON {
            return;
        }
        let sweep = normalized_sweep(start_angle, end_angle, counter_clockwise);
        let length = sweep.abs() * radius_x.max(radius_y);
        let segments = curve_segments(length, self.curve_tolerance).max(8);
        let cos_rotation = rotation.cos();
        let sin_rotation = rotation.sin();
        for index in 0..=segments {
            let t = index as f32 / segments as f32;
            let angle = start_angle + sweep * t;
            let local_x = radius_x * angle.cos();
            let local_y = radius_y * angle.sin();
            let point = Point::new(
                center.x + local_x * cos_rotation - local_y * sin_rotation,
                center.y + local_x * sin_rotation + local_y * cos_rotation,
            );
            if index == 0 && self.current_point().is_none() {
                self.move_to(point.x, point.y);
            } else {
                self.line_to(point.x, point.y);
            }
        }
    }

    pub fn bounds(&self, transform: Transform2D) -> Option<Rect> {
        points_bounds(self.subpaths.iter().flat_map(|subpath| {
            subpath.points.iter().map(move |point| {
                let (x, y) = transform.transform_point(point.x, point.y);
                Point::new(x, y)
            })
        }))
    }

    fn current_point(&self) -> Option<Point> {
        self.subpaths.last()?.points.last().copied()
    }
}

fn curve_segments(length: f32, tolerance: f32) -> usize {
    ((length / tolerance.max(0.05)).sqrt().ceil() as usize).clamp(4, 128)
}

fn distance(left: Point, right: Point) -> f32 {
    let x = right.x - left.x;
    let y = right.y - left.y;
    (x * x + y * y).sqrt()
}

fn normalized_sweep(start: f32, end: f32, counter_clockwise: bool) -> f32 {
    let mut sweep = (end - start) % TAU;
    if !counter_clockwise && sweep < 0.0 {
        sweep += TAU;
    } else if counter_clockwise && sweep > 0.0 {
        sweep -= TAU;
    }
    if sweep.abs() <= f32::EPSILON && (end - start).abs() >= TAU - f32::EPSILON {
        if counter_clockwise { -TAU } else { TAU }
    } else {
        sweep.clamp(-TAU, TAU)
    }
}

fn points_bounds(points: impl IntoIterator<Item = Point>) -> Option<Rect> {
    let mut points = points.into_iter();
    let first = points.next()?;
    let (mut min_x, mut max_x) = (first.x, first.x);
    let (mut min_y, mut max_y) = (first.y, first.y);
    for point in points {
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    Some(Rect::new(min_x, min_y, max_x - min_x, max_y - min_y))
}

#[cfg(test)]
mod tests;
