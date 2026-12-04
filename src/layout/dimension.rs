//! 响应式尺寸系统 - 支持 Auto、Fixed、Percent 等布局模式

use serde::{Deserialize, Serialize};

/// 尺寸类型 - 支持响应式布局
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum Dimension {
    /// 自动尺寸 - 根据内容计算
    #[default]
    Auto,
    /// 固定尺寸 - 像素值
    Fixed(f32),
    /// 百分比 - 相对于父容器
    Percent(f32),
}

impl Dimension {
    /// 计算实际尺寸
    ///
    /// # 参数
    /// - `parent_size`: 父容器尺寸
    /// - `content_size`: 内容尺寸（用于 Auto 模式）
    pub fn resolve(&self, parent_size: f32, content_size: f32) -> f32 {
        match self {
            Dimension::Auto => content_size,
            Dimension::Fixed(value) => *value,
            Dimension::Percent(percent) => parent_size * percent / 100.0,
        }
    }

    /// 是否是自动尺寸
    pub fn is_auto(&self) -> bool {
        matches!(self, Dimension::Auto)
    }

    /// 是否是固定尺寸
    pub fn is_fixed(&self) -> bool {
        matches!(self, Dimension::Fixed(_))
    }

    /// 是否是百分比
    pub fn is_percent(&self) -> bool {
        matches!(self, Dimension::Percent(_))
    }
}

impl From<f32> for Dimension {
    fn from(value: f32) -> Self {
        Dimension::Fixed(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auto() {
        let dim = Dimension::Auto;
        assert_eq!(dim.resolve(1000.0, 300.0), 300.0);
    }

    #[test]
    fn test_fixed() {
        let dim = Dimension::Fixed(500.0);
        assert_eq!(dim.resolve(1000.0, 300.0), 500.0);
    }

    #[test]
    fn test_percent() {
        let dim = Dimension::Percent(50.0);
        assert_eq!(dim.resolve(1000.0, 300.0), 500.0);
    }
}
