//! 用生产SVG栅格化、字形和GPU UI Pass审查原生类型图标；不是领域渲染证明。
use super::{UIRenderContext, draw};
use crate::{Point, Rect, SemanticIcon, TextAlign, TextBaseline};
use std::{path::Path, sync::Arc};
pub(super) fn capture(output: &str, device: &Arc<wgpu::Device>, queue: &Arc<wgpu::Queue>) {
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.0),
        ("dark", crate::editor_dark_theme(), 1.0),
        ("dark-150", crate::editor_dark_theme(), 1.5),
    ] {
        crate::set_theme(theme.clone());
        let mut ctx = UIRenderContext::new_with_scale_factor(
            (1240.0 * scale) as u32,
            (720.0 * scale) as u32,
            scale,
            theme.clone(),
            Arc::clone(device),
            Arc::clone(queue),
        )
        .unwrap();
        let background = if name == "light" {
            [0.96, 0.96, 0.96, 1.0]
        } else {
            [0.12, 0.12, 0.12, 1.0]
        };
        ctx.fill_rounded_rect(Rect::new(0., 0., 1240., 720.), 1240., 720., 0., background);
        ctx.draw_text(
            "Xor · 原生文件图标审查 / Native file icons",
            Point::new(20., 18.),
            TextAlign::Left,
            TextBaseline::Top,
            theme.colors.text_primary,
            17.,
        );
        for (index, info) in xor_document::catalog().iter().enumerate() {
            let x = 20. + (index % 4) as f32 * 306.;
            let y = 64. + (index / 4) as f32 * 68.;
            let icon = SemanticIcon::from_key(&info.icon).expect("原生图标语义有效");
            assert!(ctx.draw_semantic_icon(icon, Point::new(x, y), 24., theme.colors.text_primary));
            ctx.draw_text(
                &format!("{} {}", info.title, info.suffix),
                Point::new(x + 35., y),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_primary,
                13.,
            );
            ctx.draw_text(
                icon.key(),
                Point::new(x + 35., y + 22.),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                11.,
            );
        }
        for (index, (icon, label)) in [
            (SemanticIcon::Curve, "曲线"),
            (SemanticIcon::Polygon, "多边形"),
            (SemanticIcon::Split, "打断"),
            (SemanticIcon::Extend, "延伸"),
            (SemanticIcon::Offset, "偏移"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 20. + index as f32 * 240.;
            assert!(ctx.draw_semantic_icon(
                icon,
                Point::new(x, 650.),
                24.,
                theme.colors.text_primary
            ));
            ctx.draw_text(
                label,
                Point::new(x + 35., 650.),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_primary,
                13.,
            );
            ctx.draw_text(
                icon.key(),
                Point::new(x + 35., 672.),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                11.,
            );
        }
        image::save_buffer(
            Path::new(output).join(format!("native-icons-{name}.png")),
            &draw::capture(device, queue, &ctx),
            ctx.width,
            ctx.height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}
