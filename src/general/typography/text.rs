//! 原所有者的text职责；复用同一模型和执行合同。
use super::*;

/// Text 基础文本组件
#[derive(Debug, Clone)]
pub struct Text {
    /// 文本内容
    pub text: String,
    /// 文本类型
    pub type_: TypographyType,
    /// 是否禁用
    pub disabled: bool,
    /// 是否删除线
    pub delete: bool,
    /// 是否下划线
    pub underline: bool,
    /// 是否斜体
    pub italic: bool,
    /// 是否加粗
    pub strong: bool,
    /// 是否代码样式
    pub code: bool,
    /// 是否键盘样式
    pub keyboard: bool,
    /// 是否标记样式
    pub mark: bool,
    /// 字体大小
    pub font_size: f32,
    /// Optional explicit text color.
    pub color: Option<[f32; 4]>,
    /// 位置和大小
    /// 变换
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Text {
    /// 创建新的文本
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            type_: TypographyType::Default,
            disabled: false,
            delete: false,
            underline: false,
            italic: false,
            strong: false,
            code: false,
            keyboard: false,
            mark: false,
            font_size: 14.0,
            transform: ComponentTransform::default(),
            color: None,
            size: (0.0, 0.0),
            layout_props: LayoutProps::default(),
        }
    }

    /// 设置文本类型
    pub fn type_(mut self, type_: TypographyType) -> Self {
        self.type_ = type_;
        self
    }

    /// 设置是否禁用
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设置删除线
    pub fn delete(mut self, delete: bool) -> Self {
        self.delete = delete;
        self
    }

    /// 设置下划线
    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// 设置斜体
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// 设置加粗
    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// 设置代码样式
    pub fn code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }

    /// 设置键盘样式
    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// 设置标记样式
    pub fn mark(mut self, mark: bool) -> Self {
        self.mark = mark;
        self
    }

    /// 设置字体大小
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    pub fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }

    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(0.0), height.max(0.0));
        self
    }

    /// 设置位置
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
}

impl Component for Text {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        let width = if self.size.0 > 0.0 {
            self.size.0
        } else {
            use unicode_segmentation::UnicodeSegmentation;
            self.text.graphemes(true).count() as f32 * self.font_size * 0.6
        };
        let height = if self.size.1 > 0.0 {
            self.size.1
        } else {
            self.font_size * 1.5
        };
        Rect::new(0.0, 0.0, width, height)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let mut color = self.color.unwrap_or_else(|| self.type_.color(&theme));

        if self.disabled {
            color[3] *= 0.4;
        }

        // 如果是标记样式，先绘制背景
        if self.mark {
            let text_width = ctx.measure_text(&self.text, self.font_size);
            ctx.fill_rounded_rect(
                Rect::new(-2.0, -2.0, text_width + 4.0, self.font_size + 4.0),
                text_width + 4.0,
                self.font_size + 4.0,
                0.0,
                [1.0, 1.0, 0.0, 0.3],
            );
        }

        // 如果是代码或键盘样式，绘制背景
        if self.code || self.keyboard {
            let text_width = ctx.measure_text(&self.text, self.font_size);
            let bg_color = if self.keyboard {
                [0.9, 0.9, 0.9, 1.0]
            } else {
                [0.95, 0.95, 0.95, 1.0]
            };

            ctx.fill_rounded_rect(
                Rect::new(-4.0, -2.0, text_width + 8.0, self.font_size + 4.0),
                text_width + 8.0,
                self.font_size + 4.0,
                2.0,
                bg_color,
            );
        }

        ctx.draw_text(
            &self.text,
            Point::new(0.0, 0.0),
            TextAlign::Left,
            TextBaseline::Top,
            color,
            self.font_size,
        );

        // 绘制装饰线
        if self.delete || self.underline {
            let text_width = ctx.measure_text(&self.text, self.font_size);
            let line_y = if self.delete {
                self.font_size * 0.5
            } else {
                self.font_size + 2.0
            };

            ctx.draw_line(
                Point::new(0.0, line_y),
                Point::new(text_width, line_y),
                1.0,
                color,
            );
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
