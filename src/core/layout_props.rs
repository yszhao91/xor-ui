/// 布局属性 - 类似 CSS 的布局系统
///
/// 这些属性影响组件在父容器中的布局行为，类似于 CSS 的 flexbox 属性。
/// 父容器的布局算法会读取这些属性来决定子组件的最终位置和尺寸。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LayoutProps {
    /// 外边距 (top, right, bottom, left)
    pub margin: (f32, f32, f32, f32),

    /// Flex grow factor - 当有额外空间时，组件如何增长
    /// 0.0 = 不增长，1.0 = 按比例增长
    pub flex_grow: f32,

    /// Flex shrink factor - 当空间不足时，组件如何收缩
    /// 0.0 = 不收缩，1.0 = 按比例收缩
    pub flex_shrink: f32,

    /// Flex basis - 组件的初始尺寸（在分配额外空间之前）
    /// None = 使用组件的 preferred_size
    pub flex_basis: Option<f32>,

    /// 在交叉轴上的对齐方式（覆盖父容器的 align_items）
    pub align_self: Option<FlexAlign>,

    /// 最小宽度
    pub min_width: Option<f32>,

    /// 最大宽度
    pub max_width: Option<f32>,

    /// 最小高度
    pub min_height: Option<f32>,

    /// 最大高度
    pub max_height: Option<f32>,

    /// 定位属性
    pub position: Option<crate::layout::PositionConfig>,
}

/// Flex 对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FlexAlign {
    /// 起始位置对齐
    Start,
    /// 居中对齐
    Center,
    /// 结束位置对齐
    End,
    /// 拉伸填充
    Stretch,
}

impl Default for LayoutProps {
    fn default() -> Self {
        Self {
            margin: (0.0, 0.0, 0.0, 0.0),
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: None,
            align_self: None,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            position: None,
        }
    }
}

impl LayoutProps {
    /// 创建新的布局属性（使用默认值）
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置外边距（统一值）
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = (margin, margin, margin, margin);
        self
    }

    /// 设置外边距（垂直、水平）
    pub fn margin_vh(mut self, vertical: f32, horizontal: f32) -> Self {
        self.margin = (vertical, horizontal, vertical, horizontal);
        self
    }

    /// 设置外边距（上、右、下、左）
    pub fn margin_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.margin = (top, right, bottom, left);
        self
    }

    /// 设置 flex-grow
    pub fn flex_grow(mut self, grow: f32) -> Self {
        self.flex_grow = grow;
        self
    }

    /// 设置 flex-shrink
    pub fn flex_shrink(mut self, shrink: f32) -> Self {
        self.flex_shrink = shrink;
        self
    }

    /// 设置 flex-basis
    pub fn flex_basis(mut self, basis: f32) -> Self {
        self.flex_basis = Some(basis);
        self
    }

    /// 设置 align-self
    pub fn align_self(mut self, align: FlexAlign) -> Self {
        self.align_self = Some(align);
        self
    }

    /// 设置最小宽度
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// 设置最大宽度
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// 设置最小高度
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    /// 设置最大高度
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    /// 设置定位属性
    pub fn position(mut self, position: crate::layout::PositionConfig) -> Self {
        self.position = Some(position);
        self
    }

    /// 获取总的水平外边距
    pub fn margin_horizontal(&self) -> f32 {
        self.margin.1 + self.margin.3
    }

    /// 获取总的垂直外边距
    pub fn margin_vertical(&self) -> f32 {
        self.margin.0 + self.margin.2
    }
}
