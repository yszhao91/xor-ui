//! 原样式控件的独立绘制职责。

use super::*;

#[derive(Debug, Clone)]
pub struct StyledText {
    pub text: String,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub style: StyleProps,
    pub align: TextAlign,
    pub baseline: TextBaseline,
    pub overlay: bool,
}

impl StyledText {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (100.0, 20.0),
            style: StyleProps::default(),
            align: TextAlign::Left,
            baseline: TextBaseline::Top,
            overlay: false,
        }
    }

    /// 显式宽高定义正文矩形，位置为矩形左上角；无尺寸保留原基线锚点。
    pub fn style(mut self, style: StyleProps) -> Self {
        self.size = (
            style.width.unwrap_or(self.size.0),
            style.height.unwrap_or(self.size.1),
        );
        self.style = style;
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn baseline(mut self, baseline: TextBaseline) -> Self {
        self.baseline = baseline;
        self
    }

    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }
}

impl Component for StyledText {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.style.is_visible() {
            return;
        }

        let theme = current_theme();
        let padding = self.style.padding.unwrap_or_default();
        let border_radius = self.style.border.radius.unwrap_or(0.0);
        let width = self
            .style
            .width
            .unwrap_or_else(|| self.size.0 + padding.horizontal());
        let height = self
            .style
            .height
            .unwrap_or_else(|| self.size.1 + padding.vertical());

        let bounds = Rect::new(0.0, 0.0, width, height);
        // 显式矩形标签使用控件边界；无尺寸文本仍保留原基线锚点语义。
        let bounded = self.style.width.is_some() && self.style.height.is_some();
        let clips = bounded || self.style.clips_overflow();
        if clips {
            ctx.push_clip(bounds);
        }

        if let Some(background) = self.style.background {
            ctx.fill_rounded_rect(
                bounds,
                width,
                height,
                border_radius,
                self.style.apply_opacity(background),
            );
        }

        let border_width = self.style.border.width.unwrap_or(0.0);
        if border_width > 0.0 && self.style.border.line_style != Some(BorderLineStyle::None) {
            let border_color = self
                .style
                .apply_opacity(self.style.border.color.unwrap_or(theme.colors.border));
            let dash = border_dash_pattern(&self.style);
            ctx.stroke_rounded_rect(bounds, border_radius, border_width, border_color, dash);
        }

        let color = self
            .style
            .apply_opacity(self.style.text.color.unwrap_or(theme.colors.text_primary));
        let font_size = self.style.text.font_size.unwrap_or(14.0);
        let display_text = transform_text(&self.text, self.style.text.text_transform);
        let align = self.style.text.text_align.unwrap_or(self.align);
        let content_width = (width - padding.horizontal()).max(0.0);
        let position_x = match align {
            TextAlign::Left => padding.left,
            TextAlign::Center => padding.left + content_width / 2.0,
            TextAlign::Right => width - padding.right,
        };
        let position_y = if bounded {
            match self.baseline {
                TextBaseline::Top => padding.top,
                TextBaseline::Middle => padding.top + (height - padding.vertical()).max(0.0) / 2.0,
                TextBaseline::Bottom => height - padding.bottom,
            }
        } else {
            padding.top
        };
        let position = Point::new(position_x, position_y);
        // 字体族与字重必须进入真实字体整形及字形缓存，不能只存为样式元数据。
        let paint = crate::core::renderer::TextPaint {
            align,
            baseline: self.baseline,
            color,
            font_size,
            style: crate::core::font::FontTextStyle::from_css(
                self.style.text.font_family,
                self.style.text.font_weight,
            ),
        };
        if self.overlay {
            ctx.draw_text_paint_overlay(&display_text, position, paint);
        } else {
            ctx.draw_text_paint(&display_text, position, paint);
        }

        if let Some(decoration) = self.style.text.text_decoration {
            draw_text_decoration(ctx, decoration, bounds, padding, color, font_size);
        }

        if clips {
            ctx.pop_clip();
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
}
