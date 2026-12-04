//! Canvas 填充与描边画笔。

use crate::core::Point;

/// 渐变色标。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasColorStop {
    pub offset: f32,
    pub color: [f32; 4],
}

impl CanvasColorStop {
    pub fn new(offset: f32, color: [f32; 4]) -> Self {
        Self {
            offset: offset.clamp(0.0, 1.0),
            color,
        }
    }
}

/// Canvas 渐变。
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasGradient {
    Linear {
        start: Point,
        end: Point,
        stops: Vec<CanvasColorStop>,
    },
    Radial {
        start_center: Point,
        start_radius: f32,
        end_center: Point,
        end_radius: f32,
        stops: Vec<CanvasColorStop>,
    },
}

impl CanvasGradient {
    pub fn linear(start: Point, end: Point) -> Self {
        Self::Linear {
            start,
            end,
            stops: default_stops(),
        }
    }

    pub fn radial(
        start_center: Point,
        start_radius: f32,
        end_center: Point,
        end_radius: f32,
    ) -> Self {
        Self::Radial {
            start_center,
            start_radius: start_radius.max(0.0),
            end_center,
            end_radius: end_radius.max(0.0),
            stops: default_stops(),
        }
    }

    pub fn add_color_stop(&mut self, offset: f32, color: [f32; 4]) {
        let stops = match self {
            Self::Linear { stops, .. } | Self::Radial { stops, .. } => stops,
        };
        stops.push(CanvasColorStop::new(offset, color));
        stops.sort_by(|left, right| left.offset.total_cmp(&right.offset));
    }

    pub(crate) fn color_at(&self, point: Point, alpha: f32) -> [f32; 4] {
        let position = match self {
            Self::Linear { start, end, .. } => {
                let delta_x = end.x - start.x;
                let delta_y = end.y - start.y;
                let length_sq = delta_x * delta_x + delta_y * delta_y;
                if length_sq <= f32::EPSILON {
                    1.0
                } else {
                    ((point.x - start.x) * delta_x + (point.y - start.y) * delta_y) / length_sq
                }
            }
            Self::Radial {
                start_center,
                start_radius,
                end_center,
                end_radius,
                ..
            } => {
                let center_dx = end_center.x - start_center.x;
                let center_dy = end_center.y - start_center.y;
                let center_distance = (center_dx * center_dx + center_dy * center_dy).sqrt();
                let point_dx = point.x - start_center.x;
                let point_dy = point.y - start_center.y;
                let distance = (point_dx * point_dx + point_dy * point_dy).sqrt();
                let span = (end_radius - start_radius).abs() + center_distance;
                if span <= f32::EPSILON {
                    1.0
                } else {
                    (distance - start_radius) / span
                }
            }
        };
        sample_stops(self.stops(), position.clamp(0.0, 1.0), alpha)
    }

    fn stops(&self) -> &[CanvasColorStop] {
        match self {
            Self::Linear { stops, .. } | Self::Radial { stops, .. } => stops,
        }
    }
}

/// Canvas 画笔。
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasPaint {
    Solid([f32; 4]),
    Gradient(CanvasGradient),
}

impl CanvasPaint {
    pub fn solid(color: [f32; 4]) -> Self {
        Self::Solid(color)
    }

    pub fn linear_gradient(start: Point, end: Point) -> Self {
        Self::Gradient(CanvasGradient::linear(start, end))
    }

    pub fn radial_gradient(
        start_center: Point,
        start_radius: f32,
        end_center: Point,
        end_radius: f32,
    ) -> Self {
        Self::Gradient(CanvasGradient::radial(
            start_center,
            start_radius,
            end_center,
            end_radius,
        ))
    }

    pub fn add_color_stop(&mut self, offset: f32, color: [f32; 4]) -> bool {
        let Self::Gradient(gradient) = self else {
            return false;
        };
        gradient.add_color_stop(offset, color);
        true
    }

    pub(crate) fn color_at(&self, point: Point, alpha: f32) -> [f32; 4] {
        match self {
            Self::Solid(color) => {
                let mut color = *color;
                color[3] *= alpha.clamp(0.0, 1.0);
                color
            }
            Self::Gradient(gradient) => gradient.color_at(point, alpha),
        }
    }
}

impl Default for CanvasPaint {
    fn default() -> Self {
        Self::Solid([0.0, 0.0, 0.0, 1.0])
    }
}

fn default_stops() -> Vec<CanvasColorStop> {
    Vec::new()
}

fn sample_stops(stops: &[CanvasColorStop], position: f32, alpha: f32) -> [f32; 4] {
    let Some(first) = stops.first() else {
        return [0.0, 0.0, 0.0, 0.0];
    };
    let right_index = stops
        .iter()
        .position(|stop| stop.offset >= position)
        .unwrap_or(stops.len() - 1);
    let right = stops[right_index];
    let left = stops
        .get(right_index.saturating_sub(1))
        .copied()
        .unwrap_or(*first);
    let span = (right.offset - left.offset).max(f32::EPSILON);
    let mix = ((position - left.offset) / span).clamp(0.0, 1.0);
    let mut color = [0.0; 4];
    for (channel, value) in color.iter_mut().enumerate() {
        *value = left.color[channel] + (right.color[channel] - left.color[channel]) * mix;
    }
    color[3] *= alpha.clamp(0.0, 1.0);
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_gradient_interpolates_color_stops() {
        let mut paint = CanvasPaint::linear_gradient(Point::new(0.0, 0.0), Point::new(100.0, 0.0));
        paint.add_color_stop(0.0, [1.0, 0.0, 0.0, 1.0]);
        paint.add_color_stop(1.0, [0.0, 0.0, 1.0, 1.0]);
        let color = paint.color_at(Point::new(50.0, 0.0), 0.5);
        assert!((color[0] - 0.5).abs() <= 0.01);
        assert!((color[2] - 0.5).abs() <= 0.01);
        assert!((color[3] - 0.5).abs() <= 0.01);
    }
}
