//! 原所有者的shadows职责；复用同一模型和执行合同。
use super::*;

/// 阴影配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowConfig {
    pub none: Shadow,
    pub small: Shadow,
    pub medium: Shadow,
    pub large: Shadow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: [f32; 4],
}

impl ShadowConfig {
    pub fn light_shadow() -> Self {
        Self {
            none: Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 0.0,
                color: [0.0, 0.0, 0.0, 0.0],
            },
            small: Shadow {
                x: 0.0,
                y: 1.0,
                blur: 2.0,
                spread: 0.0,
                color: [0.0, 0.0, 0.0, 0.08],
            },
            medium: Shadow {
                x: 0.0,
                y: 4.0,
                blur: 6.0,
                spread: -1.0,
                color: [0.0, 0.0, 0.0, 0.10],
            },
            large: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 15.0,
                spread: -3.0,
                color: [0.0, 0.0, 0.0, 0.10],
            },
        }
    }

    pub fn dark_shadow() -> Self {
        Self {
            none: Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 0.0,
                color: [0.0, 0.0, 0.0, 0.0],
            },
            small: Shadow {
                x: 0.0,
                y: 1.0,
                blur: 2.0,
                spread: 0.0,
                color: [0.0, 0.0, 0.0, 0.30],
            },
            medium: Shadow {
                x: 0.0,
                y: 4.0,
                blur: 6.0,
                spread: -1.0,
                color: [0.0, 0.0, 0.0, 0.40],
            },
            large: Shadow {
                x: 0.0,
                y: 10.0,
                blur: 15.0,
                spread: -3.0,
                color: [0.0, 0.0, 0.0, 0.50],
            },
        }
    }
}

/// Box shadow configuration
#[derive(Debug, Clone, PartialEq)]
pub struct BoxShadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur_radius: f32,
    pub spread_radius: f32,
    pub color: Color,
}
