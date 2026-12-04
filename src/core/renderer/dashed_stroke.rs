//! 原渲染器的dashed stroke职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    /// 绘制虚线圆角矩形边框
    pub(super) fn stroke_rounded_rect_dashed(
        &mut self,
        rect: Rect,
        radius: f32,
        stroke_width: f32,
        color: [f32; 4],
        dash_pattern: &[f32],
    ) {
        let width = rect.width;
        let height = rect.height;
        if dash_pattern.is_empty() {
            return;
        }

        // 简化实现：只处理直线段的虚线，圆角部分用实线
        let half_stroke = stroke_width / 2.0;

        // 四条边的起点和终点
        let edges = [
            // 上边：从左上角到右上角
            (
                (rect.x + radius, rect.y + half_stroke),
                (rect.x + width - radius, rect.y + half_stroke),
            ),
            // 右边：从右上角到右下角
            (
                (rect.x + width - half_stroke, rect.y + radius),
                (rect.x + width - half_stroke, rect.y + height - radius),
            ),
            // 下边：从右下角到左下角
            (
                (rect.x + width - radius, rect.y + height - half_stroke),
                (rect.x + radius, rect.y + height - half_stroke),
            ),
            // 左边：从左下角到左上角
            (
                (rect.x + half_stroke, rect.y + height - radius),
                (rect.x + half_stroke, rect.y + radius),
            ),
        ];

        // 绘制每条边的虚线
        for ((x1, y1), (x2, y2)) in edges.iter() {
            self.draw_dashed_line(
                Point::new(*x1, *y1),
                Point::new(*x2, *y2),
                stroke_width,
                color,
                dash_pattern,
            );
        }

        // 绘制圆角（实线）
        if radius > 0.0 {
            let corners = [
                (
                    rect.x + radius,
                    rect.y + radius,
                    std::f32::consts::PI,
                    std::f32::consts::PI * 1.5,
                ),
                (
                    rect.x + width - radius,
                    rect.y + radius,
                    std::f32::consts::PI * 1.5,
                    std::f32::consts::PI * 2.0,
                ),
                (
                    rect.x + width - radius,
                    rect.y + height - radius,
                    0.0,
                    std::f32::consts::PI * 0.5,
                ),
                (
                    rect.x + radius,
                    rect.y + height - radius,
                    std::f32::consts::PI * 0.5,
                    std::f32::consts::PI,
                ),
            ];

            for (cx, cy, start_angle, end_angle) in corners.iter() {
                let segments = 8;
                for i in 0..segments {
                    let angle1 =
                        start_angle + (i as f32 / segments as f32) * (end_angle - start_angle);
                    let angle2 = start_angle
                        + ((i + 1) as f32 / segments as f32) * (end_angle - start_angle);

                    let outer_x1 = cx + radius * angle1.cos();
                    let outer_y1 = cy + radius * angle1.sin();
                    let outer_x2 = cx + radius * angle2.cos();
                    let outer_y2 = cy + radius * angle2.sin();

                    let inner_r = (radius - stroke_width).max(0.0);
                    let inner_x1 = cx + inner_r * angle1.cos();
                    let inner_y1 = cy + inner_r * angle1.sin();
                    let inner_x2 = cx + inner_r * angle2.cos();
                    let inner_y2 = cy + inner_r * angle2.sin();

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
        }
    }

    /// 绘制虚线
    fn draw_dashed_line(
        &mut self,
        start: Point,
        end: Point,
        thickness: f32,
        color: [f32; 4],
        dash_pattern: &[f32],
    ) {
        let Point { x: x1, y: y1 } = start;
        let Point { x: x2, y: y2 } = end;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let length = (dx * dx + dy * dy).sqrt();

        if length < 0.001 {
            return;
        }

        let dir_x = dx / length;
        let dir_y = dy / length;

        let mut current_pos = 0.0;
        let mut pattern_index = 0;
        let mut is_dash = true; // 第一段是实线

        while current_pos < length {
            let segment_length =
                dash_pattern[pattern_index % dash_pattern.len()].min(length - current_pos);

            if is_dash {
                // 绘制实线段
                let start_x = x1 + dir_x * current_pos;
                let start_y = y1 + dir_y * current_pos;
                let end_x = x1 + dir_x * (current_pos + segment_length);
                let end_y = y1 + dir_y * (current_pos + segment_length);

                // 使用矩形绘制线段
                let perp_x = -dir_y * thickness / 2.0;
                let perp_y = dir_x * thickness / 2.0;

                let base = self.shape_renderer.vertices.len() as u32;
                self.shape_renderer.vertices.extend_from_slice(&[
                    ShapeVertex {
                        position: [start_x + perp_x, start_y + perp_y],
                        color,
                        uv: [0.0, 0.0],
                    },
                    ShapeVertex {
                        position: [end_x + perp_x, end_y + perp_y],
                        color,
                        uv: [1.0, 0.0],
                    },
                    ShapeVertex {
                        position: [end_x - perp_x, end_y - perp_y],
                        color,
                        uv: [1.0, 1.0],
                    },
                    ShapeVertex {
                        position: [start_x - perp_x, start_y - perp_y],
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

            current_pos += segment_length;
            pattern_index += 1;
            is_dash = !is_dash;
        }
    }
}
