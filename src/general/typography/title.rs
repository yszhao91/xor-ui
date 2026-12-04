//! 原所有者的title职责；复用同一模型和执行合同。
use super::*;

/// 标题级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleLevel {
    /// h1 - 38px
    H1,
    /// h2 - 30px
    H2,
    /// h3 - 24px
    H3,
    /// h4 - 20px
    H4,
    /// h5 - 16px
    H5,
}

impl TitleLevel {
    /// 获取字体大小
    pub fn font_size(&self) -> f32 {
        match self {
            TitleLevel::H1 => 38.0,
            TitleLevel::H2 => 30.0,
            TitleLevel::H3 => 24.0,
            TitleLevel::H4 => 20.0,
            TitleLevel::H5 => 16.0,
        }
    }

    /// 获取行高
    pub fn line_height(&self) -> f32 {
        match self {
            TitleLevel::H1 => 1.23,
            TitleLevel::H2 => 1.35,
            TitleLevel::H3 => 1.35,
            TitleLevel::H4 => 1.4,
            TitleLevel::H5 => 1.5,
        }
    }

    /// 获取字重
    pub fn font_weight(&self) -> u16 {
        600 // Ant Design 标题默认使用 600
    }
}

/// Title 标题组件
#[derive(Debug, Clone)]
pub struct Title {
    /// 文本内容
    pub text: String,
    /// 标题级别
    pub level: TitleLevel,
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
    /// 文本对齐
    pub align: TextAlign,
    /// 变换
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Title {
    /// 创建新的标题
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: TitleLevel::H1,
            type_: TypographyType::Default,
            disabled: false,
            copyable: false,
            delete: false,
            underline: false,
            italic: false,
            align: TextAlign::Left,
            transform: ComponentTransform::default(),
            size: (200.0, 40.0),
            layout_props: LayoutProps::default(),
        }
    }

    /// 设置标题级别
    pub fn level(mut self, level: TitleLevel) -> Self {
        self.level = level;
        self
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

    /// 设置对齐方式
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// 设置位置
    pub fn position(self, _x: f32, _y: f32) -> Self {
        self
    }
}

impl Component for Title {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let mut color = self.type_.color(&theme);

        if self.disabled {
            color[3] *= 0.4; // 禁用时透明度降低
        }

        let font_size = self.level.font_size();

        // draw_text 参数顺序: text, pos, align, baseline, color, font_size
        ctx.draw_text(
            &self.text,
            Point::new(0.0, 0.0),
            self.align,
            TextBaseline::Top,
            color,
            font_size,
        );

        // 绘制装饰线 - 使用 add_rect 模拟线条
        if self.delete || self.underline {
            let text_width = ctx.measure_text(&self.text, font_size);
            let line_y = if self.delete {
                font_size * 0.5 // 删除线在中间
            } else {
                font_size + 2.0 // 下划线在底部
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
