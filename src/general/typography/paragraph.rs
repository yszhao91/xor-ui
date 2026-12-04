//! 原所有者的paragraph职责；复用同一模型和执行合同。
use super::*;

/// Paragraph 段落组件
#[derive(Debug, Clone)]
pub struct Paragraph {
    /// 文本内容
    pub text: String,
    /// 文本类型
    pub type_: TypographyType,
    /// 是否禁用
    pub disabled: bool,
    /// 是否可复制
    pub copyable: bool,
    /// 是否删除线
    pub delete: bool,
    /// 是否下划线
    pub underline: bool,
    /// 是否斜体
    pub italic: bool,
    /// 是否加粗
    pub strong: bool,
    /// 文本对齐
    pub align: TextAlign,
    /// 最大行数（超出显示省略号）
    pub ellipsis_rows: Option<usize>,
    /// 位置和大小
    /// 变换
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Paragraph {
    /// 创建新的段落
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            type_: TypographyType::Default,
            disabled: false,
            copyable: false,
            delete: false,
            underline: false,
            italic: false,
            strong: false,
            align: TextAlign::Left,
            ellipsis_rows: None,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (400.0, 100.0),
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

    /// 设置是否可复制
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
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

    /// 设置对齐方式
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// 设置省略号行数
    pub fn ellipsis(mut self, rows: usize) -> Self {
        self.ellipsis_rows = Some(rows);
        self
    }

    /// 设置位置
    pub fn position(self, _x: f32, _y: f32) -> Self {
        self
    }

    /// 设置宽度
    pub fn width(mut self, width: f32) -> Self {
        self.size.0 = width;
        self
    }
}

impl Component for Paragraph {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let mut color = self.type_.color(&theme);

        if self.disabled {
            color[3] *= 0.4;
        }

        let font_size = 14.0; // Ant Design 段落默认字体大小
        let line_height = font_size * 1.5715; // Ant Design 行高

        // 简单的多行文本渲染（实际应该做文本换行处理）
        let lines: Vec<&str> = self.text.lines().collect();
        let max_lines = self.ellipsis_rows.unwrap_or(lines.len());

        for (i, line) in lines.iter().take(max_lines).enumerate() {
            let y = i as f32 * line_height;

            let display_text = if i == max_lines - 1 && lines.len() > max_lines {
                format!("{}...", line)
            } else {
                line.to_string()
            };

            ctx.draw_text(
                &display_text,
                Point::new(0.0, y),
                self.align,
                TextBaseline::Top,
                color,
                font_size,
            );

            // 绘制装饰线 - 使用 add_line
            if self.delete || self.underline {
                let text_width = ctx.measure_text(&display_text, font_size);
                let line_y = if self.delete {
                    y + font_size * 0.5
                } else {
                    y + font_size + 2.0
                };

                ctx.draw_line(
                    Point::new(0.0, line_y),
                    Point::new(text_width, line_y),
                    1.0,
                    color,
                );
            }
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
