//! Position 定位系统
//! 实现类似 CSS 的定位模式

use serde::{Deserialize, Serialize};

/// 定位模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Position {
    /// 静态定位 - 正常文档流中的位置（默认）
    #[default]
    Static,
    /// 相对定位 - 相对于正常位置偏移，但仍占据原来的空间
    Relative,
    /// 绝对定位 - 相对于最近的非 static 祖先定位，脱离文档流
    Absolute,
    /// 固定定位 - 相对于视口定位，脱离文档流
    Fixed,
}

/// 定位偏移值
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum PositionOffset {
    /// 未设置
    #[default]
    Auto,
    /// 像素值
    Px(f32),
    /// 百分比（相对于包含块）
    Percent(f32),
}

impl PositionOffset {
    /// 解析为实际像素值
    pub fn resolve(&self, container_size: f32) -> Option<f32> {
        match self {
            PositionOffset::Auto => None,
            PositionOffset::Px(value) => Some(*value),
            PositionOffset::Percent(percent) => Some(container_size * percent / 100.0),
        }
    }

    /// 创建像素偏移
    pub fn px(value: f32) -> Self {
        PositionOffset::Px(value)
    }

    /// 创建百分比偏移
    pub fn percent(value: f32) -> Self {
        PositionOffset::Percent(value)
    }
}

/// 定位配置
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PositionConfig {
    /// 定位模式
    pub position: Position,
    /// 上边距
    pub top: PositionOffset,
    /// 右边距
    pub right: PositionOffset,
    /// 下边距
    pub bottom: PositionOffset,
    /// 左边距
    pub left: PositionOffset,
    /// Z 轴层级（用于渲染顺序）
    pub z_index: i32,
}

impl Default for PositionConfig {
    fn default() -> Self {
        Self {
            position: Position::Static,
            top: PositionOffset::Auto,
            right: PositionOffset::Auto,
            bottom: PositionOffset::Auto,
            left: PositionOffset::Auto,
            z_index: 0,
        }
    }
}

impl PositionConfig {
    /// 创建新的定位配置
    pub fn new(position: Position) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }

    /// 创建相对定位
    pub fn relative() -> Self {
        Self::new(Position::Relative)
    }

    /// 创建绝对定位
    pub fn absolute() -> Self {
        Self::new(Position::Absolute)
    }

    /// 创建固定定位
    pub fn fixed() -> Self {
        Self::new(Position::Fixed)
    }

    /// 设置上边距
    pub fn top(mut self, offset: PositionOffset) -> Self {
        self.top = offset;
        self
    }

    /// 设置右边距
    pub fn right(mut self, offset: PositionOffset) -> Self {
        self.right = offset;
        self
    }

    /// 设置下边距
    pub fn bottom(mut self, offset: PositionOffset) -> Self {
        self.bottom = offset;
        self
    }

    /// 设置左边距
    pub fn left(mut self, offset: PositionOffset) -> Self {
        self.left = offset;
        self
    }

    /// 设置 z-index
    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = z;
        self
    }

    /// 检查是否脱离文档流
    pub fn is_out_of_flow(&self) -> bool {
        matches!(self.position, Position::Absolute | Position::Fixed)
    }

    /// 检查是否需要定位计算
    pub fn needs_positioning(&self) -> bool {
        self.position != Position::Static
    }

    /// 计算最终位置（相对于包含块）
    /// 返回 (x, y) 或 None（如果使用默认位置）
    pub fn calculate_position(
        &self,
        container_width: f32,
        container_height: f32,
        element_width: f32,
        element_height: f32,
    ) -> Option<(f32, f32)> {
        if !self.needs_positioning() {
            return None;
        }

        let mut x = None;
        let mut y = None;

        // 计算 X 坐标
        if let Some(left_val) = self.left.resolve(container_width) {
            x = Some(left_val);
        } else if let Some(right_val) = self.right.resolve(container_width) {
            x = Some(container_width - right_val - element_width);
        }

        // 计算 Y 坐标
        if let Some(top_val) = self.top.resolve(container_height) {
            y = Some(top_val);
        } else if let Some(bottom_val) = self.bottom.resolve(container_height) {
            y = Some(container_height - bottom_val - element_height);
        }

        match (x, y) {
            (Some(x), Some(y)) => Some((x, y)),
            (Some(x), None) => Some((x, 0.0)),
            (None, Some(y)) => Some((0.0, y)),
            (None, None) => None,
        }
    }
}
