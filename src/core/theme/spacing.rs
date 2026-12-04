//! 原所有者的spacing职责；复用同一模型和执行合同。
use super::*;

/// 间距配置
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spacing {
    pub xs: f32,   // 4px
    pub sm: f32,   // 8px
    pub md: f32,   // 12px
    pub lg: f32,   // 16px
    pub xl: f32,   // 24px
    pub xxl: f32,  // 32px
    pub xxxl: f32, // 48px
}

impl Spacing {
    pub fn default_spacing() -> Self {
        Self {
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            xxl: 32.0,
            xxxl: 48.0,
        }
    }
}

/// 圆角配置
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BorderRadius {
    pub none: f32, // 0px
    pub xs: f32,   // 2px
    pub sm: f32,   // 4px
    pub md: f32,   // 6px
    pub lg: f32,   // 8px
    pub xl: f32,   // 12px
    pub xxl: f32,  // 16px
    pub full: f32, // 9999px
}

impl BorderRadius {
    pub fn default_radius() -> Self {
        Self {
            none: 0.0,
            xs: 2.0,
            sm: 4.0,
            md: 6.0,
            lg: 8.0,
            xl: 12.0,
            xxl: 16.0,
            full: 9999.0,
        }
    }
}

/// 动画配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotionConfig {
    pub duration_fast: f32,     // 100ms
    pub duration_normal: f32,   // 200ms
    pub duration_slow: f32,     // 300ms
    pub easing_default: String, // "cubic-bezier(0.645, 0.045, 0.355, 1.000)"
    pub easing_ease_in_out: String,
    pub easing_ease_out: String,
    pub easing_ease_in: String,
}

impl MotionConfig {
    pub fn default_config() -> Self {
        Self {
            duration_fast: 0.1,
            duration_normal: 0.2,
            duration_slow: 0.3,
            easing_default: "cubic-bezier(0.645, 0.045, 0.355, 1.000)".to_string(),
            easing_ease_in_out: "cubic-bezier(0.645, 0.045, 0.355, 1.000)".to_string(),
            easing_ease_out: "cubic-bezier(0.215, 0.610, 0.355, 1.000)".to_string(),
            easing_ease_in: "cubic-bezier(0.550, 0.055, 0.675, 0.190)".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZIndex {
    Base = 0,
    FloatButton = 999,
    Dropdown = 1050,
    Popover = 1060,
    Tooltip = 1070,
    Sticky = 1100,
    Message = 1110,
    Notification = 1120,
    Drawer = 1130,
    Fixed = 1150,
    ModalMask = 1200,
    Modal = 1210,
}
