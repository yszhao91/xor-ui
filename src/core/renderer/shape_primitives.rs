//! 原渲染器的shape primitives职责，保持原数据与算法合同。

use super::*;

impl ShapeRenderer {
    /// 添加矩形
    pub fn add_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) {
        let base = self.vertices.len() as u32;
        self.debug_fill_rects.push(DebugFillRect {
            rect: Rect::new(x, y, width, height),
            color,
        });

        self.vertices.extend_from_slice(&[
            ShapeVertex {
                position: [x, y],
                color,
                uv: [0.0, 0.0],
            },
            ShapeVertex {
                position: [x + width, y],
                color,
                uv: [1.0, 0.0],
            },
            ShapeVertex {
                position: [x + width, y + height],
                color,
                uv: [1.0, 1.0],
            },
            ShapeVertex {
                position: [x, y + height],
                color,
                uv: [0.0, 1.0],
            },
        ]);

        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// 添加圆角矩形（优化版：根据圆角大小动态调整段数）
    pub fn add_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: [f32; 4],
    ) {
        // 无效范围不能进入三角扇或 UV 除法；非正半径沿原矩形入口退化。
        if width <= 0.0
            || height <= 0.0
            || ![x, y, width, height, x + width, y + height]
                .iter()
                .all(|value| value.is_finite())
        {
            return;
        }
        let radius = if radius.is_nan() {
            0.0
        } else {
            radius.max(0.0).min(width / 2.0).min(height / 2.0)
        };
        if radius == 0.0 {
            self.add_rect(x, y, width, height, color);
            return;
        }
        self.debug_fill_rects.push(DebugFillRect {
            rect: Rect::new(x, y, width, height),
            color,
        });

        // 根据圆角大小动态调整段数，避免过度细分
        let segments = if radius < 5.0 {
            2 // 小圆角：2 段
        } else if radius < 10.0 {
            4 // 中等圆角：4 段
        } else if radius < 20.0 {
            6 // 较大圆角：6 段
        } else {
            8 // 大圆角：8 段
        };

        let base = self.vertices.len() as u32;

        // 四个角的圆心
        let corners = [
            (x + radius, y + radius),                  // 左上
            (x + width - radius, y + radius),          // 右上
            (x + width - radius, y + height - radius), // 右下
            (x + radius, y + height - radius),         // 左下
        ];

        // 起始角度
        let start_angles = [
            std::f32::consts::PI,       // 左上
            std::f32::consts::PI * 1.5, // 右上
            0.0,                        // 右下
            std::f32::consts::PI * 0.5, // 左下
        ];

        // 弧端点用精确切线坐标，保证四条直边不会受到三角函数舍入影响。
        let endpoints = [
            ((x, y + radius), (x + radius, y)),
            ((x + width - radius, y), (x + width, y + radius)),
            (
                (x + width, y + height - radius),
                (x + width - radius, y + height),
            ),
            ((x + radius, y + height), (x, y + height - radius)),
        ];
        // 第一步：完整收集每个四分之一圆弧，包括起点与终点。
        let mut points = Vec::with_capacity(4 * (segments + 1));

        // 为每个角生成顶点
        for corner_idx in 0..4 {
            let (cx, cy) = corners[corner_idx];
            let start_angle = start_angles[corner_idx];

            for i in 0..=segments {
                let point = if i == 0 {
                    endpoints[corner_idx].0
                } else if i == segments {
                    endpoints[corner_idx].1
                } else {
                    let angle =
                        start_angle + (i as f32 / segments as f32) * std::f32::consts::FRAC_PI_2;
                    (cx + radius * angle.cos(), cy + radius * angle.sin())
                };
                points.push(point);
            }
        }

        // 第二步：使用三角扇式渲染，以矩形中心为扇心
        let center_x = x + width / 2.0;
        let center_y = y + height / 2.0;

        // 添加中心点
        self.vertices.push(ShapeVertex {
            position: [center_x, center_y],
            color,
            uv: [0.5, 0.5],
        });

        // 添加所有轮廓点
        for (px, py) in &points {
            self.vertices.push(ShapeVertex {
                position: [*px, *py],
                color,
                uv: [(*px - x) / width, (*py - y) / height],
            });
        }

        // 第三步：生成索引
        let num_points = points.len() as u32;
        for i in 0..num_points {
            self.indices
                .extend_from_slice(&[base, base + 1 + i, base + 1 + (i + 1) % num_points]);
        }
    }

    /// 添加圆形
    pub fn add_circle(&mut self, cx: f32, cy: f32, radius: f32, color: [f32; 4]) {
        let segments = 32;
        let base = self.vertices.len() as u32;

        // 中心点
        self.vertices.push(ShapeVertex {
            position: [cx, cy],
            color,
            uv: [0.5, 0.5],
        });

        // 边缘点
        for i in 0..=segments {
            let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let x = cx + radius * angle.cos();
            let y = cy + radius * angle.sin();
            let u = 0.5 + 0.5 * angle.cos();
            let v = 0.5 + 0.5 * angle.sin();

            self.vertices.push(ShapeVertex {
                position: [x, y],
                color,
                uv: [u, v],
            });
        }

        // 索引
        for i in 1..=segments {
            self.indices
                .extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }

    /// 添加线条
    pub fn add_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: [f32; 4]) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();

        if len < 0.001 {
            return;
        }

        let nx = -dy / len * width / 2.0;
        let ny = dx / len * width / 2.0;

        let base = self.vertices.len() as u32;

        self.vertices.extend_from_slice(&[
            ShapeVertex {
                position: [x1 + nx, y1 + ny],
                color,
                uv: [0.0, 0.0],
            },
            ShapeVertex {
                position: [x1 - nx, y1 - ny],
                color,
                uv: [0.0, 1.0],
            },
            ShapeVertex {
                position: [x2 + nx, y2 + ny],
                color,
                uv: [1.0, 0.0],
            },
            ShapeVertex {
                position: [x2 - nx, y2 - ny],
                color,
                uv: [1.0, 1.0],
            },
        ]);

        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    }

    /// 添加已经完成三角剖分的彩色网格。
    ///
    /// Canvas 路径和渐变使用这一窄接口提交几何，避免向上层暴露
    /// `ShapeVertex` 或 GPU 缓冲区细节。
    pub fn add_colored_mesh(&mut self, vertices: &[(Point, [f32; 4])], indices: &[u32]) {
        let base = self.vertices.len() as u32;
        self.vertices
            .extend(vertices.iter().map(|(point, color)| ShapeVertex {
                position: [point.x, point.y],
                color: *color,
                uv: [0.0, 0.0],
            }));
        self.indices
            .extend(indices.iter().map(|index| base + *index));
    }
}

#[cfg(test)]
#[path = "rounded_rect_tests.rs"]
mod rounded_rect_tests;
