//! 原渲染器的rounded stroke职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    pub fn stroke_rounded_rect(
        &mut self,
        rect: Rect,
        radius: f32,
        stroke_width: f32,
        color: [f32; 4],
        dash: Option<Vec<f32>>,
    ) {
        let width = rect.width.max(0.0);
        let height = rect.height.max(0.0);
        let radius = radius.clamp(0.0, width.min(height) * 0.5);
        let stroke_width = stroke_width.clamp(0.0, width.min(height) * 0.5);
        // 应用变换
        let (offset_x, offset_y) = self.get_current_transform();
        let transformed_rect = Rect {
            x: rect.x + offset_x,
            y: rect.y + offset_y,
            width,
            height,
        };

        if self.is_rect_clipped(transformed_rect) {
            return;
        }

        // 如果有虚线模式，使用虚线渲染
        if let Some(dash_pattern) = dash {
            self.stroke_rounded_rect_dashed(
                transformed_rect,
                radius,
                stroke_width,
                color,
                &dash_pattern,
            );
            return;
        }

        if radius > 0.0 {
            let outer_segments = 8;

            let corners = [
                (transformed_rect.x + radius, transformed_rect.y + radius),
                (
                    transformed_rect.x + width - radius,
                    transformed_rect.y + radius,
                ),
                (
                    transformed_rect.x + width - radius,
                    transformed_rect.y + height - radius,
                ),
                (
                    transformed_rect.x + radius,
                    transformed_rect.y + height - radius,
                ),
            ];

            let start_angles = [
                std::f32::consts::PI,
                std::f32::consts::PI * 1.5,
                0.0,
                std::f32::consts::PI * 0.5,
            ];

            let inner_corners = [
                (transformed_rect.x + radius, transformed_rect.y + radius),
                (
                    transformed_rect.x + width - radius,
                    transformed_rect.y + radius,
                ),
                (
                    transformed_rect.x + width - radius,
                    transformed_rect.y + height - radius,
                ),
                (
                    transformed_rect.x + radius,
                    transformed_rect.y + height - radius,
                ),
            ];

            for corner_idx in 0..4 {
                let (outer_cx, outer_cy) = corners[corner_idx];
                let (inner_cx, inner_cy) = inner_corners[corner_idx];
                let start_angle = start_angles[corner_idx];

                for i in 0..outer_segments {
                    let angle1 = start_angle
                        + (i as f32 / outer_segments as f32) * std::f32::consts::FRAC_PI_2;
                    let angle2 = start_angle
                        + ((i + 1) as f32 / outer_segments as f32) * std::f32::consts::FRAC_PI_2;

                    let outer_x1 = outer_cx + radius * angle1.cos();
                    let outer_y1 = outer_cy + radius * angle1.sin();
                    let outer_x2 = outer_cx + radius * angle2.cos();
                    let outer_y2 = outer_cy + radius * angle2.sin();

                    let inner_r = (radius - stroke_width).max(0.0);
                    let inner_x1 = inner_cx + inner_r * angle1.cos();
                    let inner_y1 = inner_cy + inner_r * angle1.sin();
                    let inner_x2 = inner_cx + inner_r * angle2.cos();
                    let inner_y2 = inner_cy + inner_r * angle2.sin();

                    let base = self.shape_renderer.vertices.len() as u32;
                    self.shape_renderer.vertices.extend_from_slice(&[
                        ShapeVertex {
                            position: [outer_x1, outer_y1],
                            color,
                            uv: [0.0, 0.0],
                        },
                        ShapeVertex {
                            position: [outer_x2, outer_y2],
                            color,
                            uv: [1.0, 0.0],
                        },
                        ShapeVertex {
                            position: [inner_x2, inner_y2],
                            color,
                            uv: [1.0, 1.0],
                        },
                        ShapeVertex {
                            position: [inner_x1, inner_y1],
                            color,
                            uv: [0.0, 1.0],
                        },
                    ]);

                    self.shape_renderer.indices.extend_from_slice(&[
                        base,
                        base + 1,
                        base + 2,
                        base,
                        base + 2,
                        base + 3,
                    ]);
                }
            }

            // 圆角只负责四个四分之一圆环；四条直边必须单独补齐。
            // 旧实现遗漏了这里，导致卡片、输入框和焦点框只剩四个断裂圆角。
            let horizontal_width = (width - radius * 2.0).max(0.0);
            let vertical_height = (height - radius * 2.0).max(0.0);
            if horizontal_width > 0.0 {
                let top = Rect::new(
                    transformed_rect.x + radius,
                    transformed_rect.y,
                    horizontal_width,
                    stroke_width,
                );
                if !self.is_rect_clipped(top) {
                    self.shape_renderer
                        .add_rect(top.x, top.y, top.width, top.height, color);
                }
                let bottom = Rect::new(
                    transformed_rect.x + radius,
                    transformed_rect.y + height - stroke_width,
                    horizontal_width,
                    stroke_width,
                );
                if !self.is_rect_clipped(bottom) {
                    self.shape_renderer.add_rect(
                        bottom.x,
                        bottom.y,
                        bottom.width,
                        bottom.height,
                        color,
                    );
                }
            }
            if vertical_height > 0.0 {
                let left = Rect::new(
                    transformed_rect.x,
                    transformed_rect.y + radius,
                    stroke_width,
                    vertical_height,
                );
                if !self.is_rect_clipped(left) {
                    self.shape_renderer
                        .add_rect(left.x, left.y, left.width, left.height, color);
                }
                let right = Rect::new(
                    transformed_rect.x + width - stroke_width,
                    transformed_rect.y + radius,
                    stroke_width,
                    vertical_height,
                );
                if !self.is_rect_clipped(right) {
                    self.shape_renderer.add_rect(
                        right.x,
                        right.y,
                        right.width,
                        right.height,
                        color,
                    );
                }
            }
        } else {
            let outer_rect = Rect::new(transformed_rect.x, transformed_rect.y, width, height);
            let inner_rect = Rect::new(
                transformed_rect.x + stroke_width,
                transformed_rect.y + stroke_width,
                width - stroke_width * 2.0,
                height - stroke_width * 2.0,
            );

            let base = self.shape_renderer.vertices.len() as u32;

            self.shape_renderer.vertices.extend_from_slice(&[
                ShapeVertex {
                    position: [outer_rect.x, outer_rect.y],
                    color,
                    uv: [0.0, 0.0],
                },
                ShapeVertex {
                    position: [outer_rect.x + outer_rect.width, outer_rect.y],
                    color,
                    uv: [1.0, 0.0],
                },
                ShapeVertex {
                    position: [
                        outer_rect.x + outer_rect.width,
                        outer_rect.y + outer_rect.height,
                    ],
                    color,
                    uv: [1.0, 1.0],
                },
                ShapeVertex {
                    position: [outer_rect.x, outer_rect.y + outer_rect.height],
                    color,
                    uv: [0.0, 1.0],
                },
                ShapeVertex {
                    position: [inner_rect.x, inner_rect.y],
                    color,
                    uv: [0.0, 0.0],
                },
                ShapeVertex {
                    position: [inner_rect.x + inner_rect.width, inner_rect.y],
                    color,
                    uv: [1.0, 0.0],
                },
                ShapeVertex {
                    position: [
                        inner_rect.x + inner_rect.width,
                        inner_rect.y + inner_rect.height,
                    ],
                    color,
                    uv: [1.0, 1.0],
                },
                ShapeVertex {
                    position: [inner_rect.x, inner_rect.y + inner_rect.height],
                    color,
                    uv: [0.0, 1.0],
                },
            ]);

            self.shape_renderer.indices.extend_from_slice(&[
                base,
                base + 1,
                base + 4,
                base + 1,
                base + 5,
                base + 4,
                base + 1,
                base + 2,
                base + 5,
                base + 2,
                base + 6,
                base + 5,
                base + 2,
                base + 3,
                base + 6,
                base + 3,
                base + 7,
                base + 6,
                base + 3,
                base,
                base + 7,
                base,
                base + 4,
                base + 7,
            ]);
        }
    }
}
