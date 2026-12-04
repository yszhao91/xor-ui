//! Overflow 溢出处理
//! 定义内容溢出容器时的行为

pub use crate::core::style_props::Overflow;
use serde::{Deserialize, Serialize};

/// 双轴溢出配置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverflowConfig {
    pub x: Overflow,
    pub y: Overflow,
}

impl OverflowConfig {
    /// 创建新的溢出配置
    pub fn new(x: Overflow, y: Overflow) -> Self {
        Self { x, y }
    }

    /// 两个轴使用相同的溢出行为
    pub fn both(overflow: Overflow) -> Self {
        Self {
            x: overflow,
            y: overflow,
        }
    }

    /// 默认配置（两个轴都可见）
    pub fn visible() -> Self {
        Self::both(Overflow::Visible)
    }

    /// 隐藏溢出
    pub fn hidden() -> Self {
        Self::both(Overflow::Hidden)
    }

    /// 自动滚动
    pub fn auto() -> Self {
        Self::both(Overflow::Auto)
    }

    /// 滚动
    pub fn scroll() -> Self {
        Self::both(Overflow::Scroll)
    }

    /// 只在 Y 轴滚动（常见场景）
    pub fn scroll_y() -> Self {
        Self {
            x: Overflow::Hidden,
            y: Overflow::Auto,
        }
    }

    /// 只在 X 轴滚动
    pub fn scroll_x() -> Self {
        Self {
            x: Overflow::Auto,
            y: Overflow::Hidden,
        }
    }

    /// 检查是否需要裁剪
    pub fn needs_clipping(&self) -> bool {
        self.x != Overflow::Visible || self.y != Overflow::Visible
    }

    /// 检查是否需要滚动条
    pub fn needs_scrollbar(&self, axis: Axis) -> bool {
        match axis {
            Axis::X => matches!(self.x, Overflow::Scroll | Overflow::Auto),
            Axis::Y => matches!(self.y, Overflow::Scroll | Overflow::Auto),
        }
    }
}

impl Default for OverflowConfig {
    fn default() -> Self {
        Self::visible()
    }
}

/// 轴向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}
