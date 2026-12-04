//! 原loading动画绘制，复用组件实际文字颜色。
use super::Button;
use crate::core::{
    component::Component,
    renderer::{Point, Rect, UIRenderContext},
    style_props::StyleProps,
};
use crate::general::styled::StyledSurface;
impl Button {
    /// 绘制旋转的 loading 指示器
    pub(super) fn draw_loading_indicator(
        &self,
        ctx: &mut UIRenderContext,
        center: Point,
        size: f32,
        color: [f32; 4],
    ) {
        use std::f32::consts::PI;

        // 使用时间创建旋转动画
        let time = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as f32;
        let rotation = (time / 1000.0) * 2.0 * PI; // 每秒旋转一圈

        let radius = size / 2.0;
        let stroke_width = 2.0;

        // 绘制 3/4 圆弧（使用多个小圆点模拟）
        let dots = 12;
        let arc_length = 1.5 * PI; // 270度

        for i in 0..dots {
            let t = i as f32 / dots as f32;
            let angle = rotation + t * arc_length;

            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();

            // 渐变透明度：头部亮，尾部暗
            let alpha = 0.2 + 0.8 * t;
            let dot_color = [color[0], color[1], color[2], color[3] * alpha];

            // 渐变大小：头部大，尾部小
            let dot_size = stroke_width * (0.8 + 0.4 * t);

            let mut dot = StyledSurface::from_rect(Rect::new(
                x - dot_size / 2.0,
                y - dot_size / 2.0,
                dot_size,
                dot_size,
            ))
            .style(
                StyleProps::new()
                    .size(dot_size, dot_size)
                    .background(dot_color)
                    .border_radius(dot_size / 2.0),
            );
            Component::render(&mut dot, ctx);
        }
    }
}
