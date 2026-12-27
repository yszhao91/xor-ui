//! 按钮测量、样式与表面绘制；一次测量结果直接交给内容绘制，不新增缓存。
use super::metrics::*;
use super::{
    Button, ButtonVariant, get_button_bg_color, get_button_border_color, get_button_text_color,
};
use crate::core::{
    component::Component,
    renderer::{Point, Rect, UIRenderContext},
    style_props::StyleProps,
};
use crate::general::styled::StyledSurface;
impl Button {
    pub(super) fn render_button_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = ctx.theme.clone();

        // 获取字体大小
        let style = &self.config.style;
        let default_font_size = get_button_font_size(self.config.size);
        let font_size = style
            .as_ref()
            .and_then(|s| s.text.font_size)
            .unwrap_or(default_font_size);

        // 测量文本和图标宽度（更新缓存）
        let text_width = ctx.measure_text(&self.config.text, font_size);
        self.cached_text_width = Some(text_width);

        let icon_width = if self.config.loading && self.config.icon.is_none() {
            font_size
        } else if self.config.icon.is_some() {
            // 根据图标类型计算宽度
            match &self.config.icon {
                Some(crate::core::icon::IconType::Unicode(icon_text)) => {
                    ctx.measure_text(icon_text, font_size)
                }
                Some(crate::core::icon::IconType::Svg(_))
                | Some(crate::core::icon::IconType::Semantic(_)) => font_size * 1.2,
                Some(crate::core::icon::IconType::Image(_)) => font_size,
                _ => 0.0,
            }
        } else {
            0.0
        };
        self.cached_icon_width = Some(icon_width);

        // 计算内容总宽度
        let icon_gap = if self.config.loading && self.config.text.is_empty() {
            0.0
        } else if self.config.loading && self.config.icon.is_none() {
            8.0
        } else if self.config.icon.is_some() {
            get_button_icon_gap(self.config.size)
        } else {
            0.0
        };
        let content_width = if self.config.icon.is_some() || self.config.loading {
            icon_width + icon_gap + text_width
        } else {
            text_width
        };
        self.cached_content_width = Some(content_width);

        // 计算实际尺寸（支持自定义样式覆盖）
        let padding_x = get_button_padding_x(self.config.size) * 2.0;
        let default_width = if self.config.block || self.explicit_size {
            self.size.0
        } else {
            padding_x + content_width
        };
        let default_height = if self.explicit_size {
            self.size.1
        } else {
            get_button_height(self.config.size, &theme)
        };

        let width = style
            .as_ref()
            .and_then(|s| s.width)
            .unwrap_or(default_width);
        let height = style
            .as_ref()
            .and_then(|s| s.height)
            .unwrap_or(default_height);

        // 更新尺寸
        self.size = (width, height);

        // 获取最终的 color + variant 组合
        let (color, variant) = self.config.get_color_variant();

        // 获取颜色（支持自定义样式覆盖）
        let ghost_color = color.get_primary(&theme);
        let default_bg_color = if self.config.ghost && !self.config.disabled {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            get_button_bg_color(color, variant, &self.state, self.config.disabled, &theme)
        };
        let default_border_color = if self.config.ghost && !self.config.disabled {
            ghost_color
        } else {
            get_button_border_color(color, variant, &self.state, self.config.disabled, &theme)
        };
        let default_text_color = if self.config.ghost && !self.config.disabled {
            ghost_color
        } else {
            get_button_text_color(color, variant, &self.state, self.config.disabled, &theme)
        };

        let custom_style = style.unwrap_or_default();
        let bg_color = custom_style.background.unwrap_or(default_bg_color);
        let border_color = custom_style.border.color.unwrap_or(default_border_color);
        let text_color = custom_style.text.color.unwrap_or(default_text_color);

        // 获取圆角（支持自定义样式覆盖）
        let default_radius = self.config.shape.get_radius(&theme, height);
        let radius = custom_style.border.radius.unwrap_or(default_radius);

        // 绘制背景（使用本地坐标 0, 0）
        let mut button_style = StyleProps::new()
            .size(width, height)
            .background(bg_color)
            .border_radius(radius);

        // 绘制边框
        let has_border = matches!(
            variant,
            ButtonVariant::Solid | ButtonVariant::Outlined | ButtonVariant::Dashed
        ) || custom_style.border.color.is_some()
            || custom_style.border.width.unwrap_or(0.0) > 0.0;

        if has_border {
            button_style = button_style
                .border_color(border_color)
                .border_width(custom_style.border.width.unwrap_or(1.0));
        }
        if matches!(variant, ButtonVariant::Dashed) {
            button_style = button_style.border_dash(custom_style.border.dash.unwrap_or([6.0, 4.0]));
        } else if let Some(dash) = custom_style.border.dash {
            button_style = button_style.border_dash(dash);
        }
        let mut surface = StyledSurface::new(width, height).style(button_style);
        Component::render(&mut surface, ctx);

        // 绘制焦点框
        if self.focused {
            let focus_offset = 2.0;
            ctx.stroke_rounded_rect(
                Rect::new(
                    -focus_offset,
                    -focus_offset,
                    width + focus_offset * 2.0,
                    height + focus_offset * 2.0,
                ),
                radius,
                1.0,
                theme.colors.border_primary,
                None,
            );
        }
        self.render_caption(
            ctx,
            &super::content::CaptionLayout {
                center: Point::new(width / 2.0, height / 2.0),
                font_size,
                text_width,
                icon_width,
                icon_gap,
                text_color,
            },
        );
    }
}
