//! 共用主题、单行收缩和控件裁剪；完整错误正文仍归宿主日志。
use super::*;

fn icon(semantic: SemanticType) -> SemanticIcon {
    match semantic {
        SemanticType::Success => SemanticIcon::Success,
        SemanticType::Warning => SemanticIcon::Warning,
        SemanticType::Error => SemanticIcon::Failure,
        _ => SemanticIcon::Info,
    }
}

fn text(ctx: &mut UIRenderContext, bounds: Rect, value: &str, font: f32, color: [f32; 4]) {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    let line = value.lines().next().unwrap_or_default();
    let fitted = crate::core::text_fit::fit_text(ctx, line, bounds.width, font);
    ctx.push_clip(bounds);
    ctx.draw_text(
        &fitted,
        Point::new(bounds.x, bounds.y + bounds.height * 0.5),
        TextAlign::Left,
        TextBaseline::Middle,
        color,
        font,
    );
    ctx.pop_clip();
}

impl Alert {
    pub(super) fn render_alert(&self, ctx: &mut UIRenderContext) {
        if self.closed {
            return;
        }
        let layout = self.alert_layout();
        if layout.bounds.width <= 0.0 || layout.bounds.height <= 0.0 {
            return;
        }
        let colors = ctx.theme.colors.clone();
        let (bg, border, semantic) = match self.config.semantic_type {
            SemanticType::Success => (colors.success_bg, colors.success_border, colors.success),
            SemanticType::Warning => (colors.warning_bg, colors.warning_border, colors.warning),
            SemanticType::Error => (colors.error_bg, colors.error_border, colors.error),
            _ => (colors.info_bg, colors.info_border, colors.info),
        };
        let style = self.config.style.as_ref();
        let radius = style
            .and_then(|style| style.border_radius)
            .unwrap_or(if self.config.banner {
                0.0
            } else {
                ctx.theme.border_radius.sm
            });
        let background = style.and_then(|style| style.background).unwrap_or(bg);
        let border = style.and_then(|style| style.border_color).unwrap_or(border);
        let foreground = style
            .and_then(|style| style.color)
            .unwrap_or(colors.text_primary);
        let semantic = style.and_then(|style| style.icon_color).unwrap_or(semantic);
        ctx.push_clip(layout.bounds);
        ctx.fill_rounded_rect(
            layout.bounds,
            layout.bounds.width,
            layout.bounds.height,
            radius,
            background,
        );
        ctx.stroke_rounded_rect(
            layout.bounds,
            radius,
            style.and_then(|style| style.border_width).unwrap_or(1.0),
            border,
            None,
        );
        if let Some(bounds) = layout.icon {
            let _ = ctx.draw_semantic_icon(
                icon(self.config.semantic_type),
                Point::new(bounds.x, bounds.y),
                bounds.width,
                semantic,
            );
        }
        text(
            ctx,
            layout.message,
            &self.config.message,
            layout.font_size,
            foreground,
        );
        if let Some(bounds) = layout.description {
            let description = self.config.description.as_deref().unwrap_or_else(|| {
                self.config
                    .message
                    .split_once('\n')
                    .map_or("", |(_, tail)| tail)
            });
            text(
                ctx,
                bounds,
                description,
                layout.font_size * 0.85,
                colors.text_secondary,
            );
        }
        if let Some(bounds) = layout.close {
            let _ = ctx.draw_semantic_icon(
                SemanticIcon::Close,
                Point::new(bounds.x, bounds.y),
                bounds.width,
                if self.hovered {
                    colors.text_primary
                } else {
                    colors.text_secondary
                },
            );
        }
        ctx.pop_clip();
    }
}
