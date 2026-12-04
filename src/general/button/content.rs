//! 图标与文字共享原左右布局；只合并SVG/语义/图片重复绘制，不改变测量或资源缓存。
use super::Button;
use crate::core::{
    IconPosition, TextAlign, TextBaseline,
    icon::{CachedIconData, IconData, IconType, shared_icon},
    renderer::{Point, UIRenderContext},
};

/// 单次render的已有测量值；不存入组件或跨帧形成第二真值。
pub(super) struct CaptionLayout {
    pub center: Point,
    pub font_size: f32,
    pub text_width: f32,
    pub icon_width: f32,
    pub icon_gap: f32,
    pub text_color: [f32; 4],
}

impl Button {
    pub(super) fn render_caption(&self, ctx: &mut UIRenderContext, layout: &CaptionLayout) {
        let CaptionLayout {
            center,
            font_size,
            text_width,
            icon_width,
            icon_gap,
            text_color,
        } = *layout;
        if self.config.loading {
            let loading_size = if icon_width > 0.0 {
                icon_width
            } else {
                font_size
            };
            let loading_gap = if icon_width > 0.0 { icon_gap } else { 8.0 };
            let start_x = center.x - (loading_size + loading_gap + text_width) / 2.0;
            self.draw_loading_indicator(
                ctx,
                Point::new(start_x + loading_size / 2.0, center.y),
                loading_size,
                text_color,
            );
            if !self.config.text.is_empty() {
                ctx.draw_text(
                    &self.config.text,
                    Point::new(start_x + loading_size + loading_gap, center.y),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    text_color,
                    font_size,
                );
            }
            return;
        }
        let Some(icon) = self.config.icon.as_ref() else {
            self.draw_centered_caption(ctx, layout);
            return;
        };
        if let IconType::Unicode(text) = icon {
            let start_x = center.x - (icon_width + icon_gap + text_width) / 2.0;
            let (icon_x, text_x) = match self.config.icon_position {
                IconPosition::Left => (start_x, start_x + icon_width + icon_gap),
                IconPosition::Right => (start_x + text_width + icon_gap, start_x),
                _ => return,
            };
            // 保持原Unicode左右分支的文字/图标提交顺序。
            if self.config.icon_position == IconPosition::Left {
                ctx.draw_text(
                    text,
                    Point::new(icon_x, center.y),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    text_color,
                    font_size,
                );
            }
            ctx.draw_text(
                &self.config.text,
                Point::new(text_x, center.y),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                font_size,
            );
            if self.config.icon_position == IconPosition::Right {
                ctx.draw_text(
                    text,
                    Point::new(icon_x, center.y),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    text_color,
                    font_size,
                );
            }
            return;
        }
        let result = match icon {
            IconType::Svg(svg) => {
                use std::{
                    collections::hash_map::DefaultHasher,
                    hash::{Hash, Hasher},
                };
                let mut hasher = DefaultHasher::new();
                svg.hash(&mut hasher);
                shared_icon(&format!("svg_{:x}", hasher.finish()), || {
                    IconData::from_svg(svg, 48)
                })
            }
            IconType::Semantic(icon) => IconData::shared_semantic(*icon, 48),
            IconType::Image(path) => shared_icon(path, || {
                IconData::from_image_path(path, Some(font_size as u32))
            }),
            IconType::Texture(_) | IconType::Unicode(_) => {
                self.draw_centered_caption(ctx, layout);
                return;
            }
        };
        match result {
            Ok(icon) => self.draw_icon_caption(ctx, &icon, layout),
            Err(_) => self.draw_centered_caption(ctx, layout),
        }
    }

    fn draw_centered_caption(&self, ctx: &mut UIRenderContext, layout: &CaptionLayout) {
        ctx.draw_text(
            &self.config.text,
            layout.center,
            TextAlign::Center,
            TextBaseline::Middle,
            layout.text_color,
            layout.font_size,
        );
    }

    fn draw_icon_caption(
        &self,
        ctx: &mut UIRenderContext,
        icon: &CachedIconData,
        layout: &CaptionLayout,
    ) {
        let start_x =
            layout.center.x - (layout.icon_width + layout.icon_gap + layout.text_width) / 2.0;
        let (icon_x, text_x) = match self.config.icon_position {
            IconPosition::Left => (start_x, start_x + layout.icon_width + layout.icon_gap),
            IconPosition::Right => (start_x + layout.text_width + layout.icon_gap, start_x),
            _ => return,
        };
        if self.config.icon_position == IconPosition::Left {
            ctx.draw_cached_icon(
                icon,
                Point::new(icon_x, layout.center.y - layout.icon_width / 2.0),
                layout.icon_width,
                layout.text_color,
            );
        }
        ctx.draw_text(
            &self.config.text,
            Point::new(text_x, layout.center.y),
            TextAlign::Left,
            TextBaseline::Middle,
            layout.text_color,
            layout.font_size,
        );
        if self.config.icon_position == IconPosition::Right {
            ctx.draw_cached_icon(
                icon,
                Point::new(icon_x, layout.center.y - layout.icon_width / 2.0),
                layout.icon_width,
                layout.text_color,
            );
        }
    }
}
