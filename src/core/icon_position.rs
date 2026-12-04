use serde::{Deserialize, Serialize};

/// 图标位置
/// 统一所有组件的图标位置类型，避免重复定义
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IconPosition {
    /// 图标在左侧
    #[default]
    Left,
    /// 图标在右侧
    Right,
    /// 图标在上方（未来可能需要）
    Top,
    /// 图标在下方（未来可能需要）
    Bottom,
}

impl IconPosition {
    pub fn is_left(&self) -> bool {
        matches!(self, IconPosition::Left)
    }

    pub fn is_right(&self) -> bool {
        matches!(self, IconPosition::Right)
    }

    pub fn is_top(&self) -> bool {
        matches!(self, IconPosition::Top)
    }

    pub fn is_bottom(&self) -> bool {
        matches!(self, IconPosition::Bottom)
    }

    pub fn is_horizontal(&self) -> bool {
        matches!(self, IconPosition::Left | IconPosition::Right)
    }

    pub fn is_vertical(&self) -> bool {
        matches!(self, IconPosition::Top | IconPosition::Bottom)
    }
}
