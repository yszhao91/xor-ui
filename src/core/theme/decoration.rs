//! 原所有者的decoration职责；复用同一模型和执行合同。
use super::*;

/// 文本对齐
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// 文本基线
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextBaseline {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// 圆角类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CornerRadius {
    None,
    #[default]
    Small,
    Medium,
    Large,
    Full,
}

impl CornerRadius {
    pub fn to_f32(&self, radius: &BorderRadius) -> f32 {
        match self {
            CornerRadius::None => radius.none,
            CornerRadius::Small => radius.sm,
            CornerRadius::Medium => radius.md,
            CornerRadius::Large => radius.lg,
            CornerRadius::Full => radius.full,
        }
    }
}

/// 填充类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FillType {
    #[default]
    Solid,
    Outline,
    Text,
}

/// 变体
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Variant {
    #[default]
    Filled,
    Outlined,
    Bordered,
}

/// Gradient type
#[derive(Debug, Clone, PartialEq)]
pub enum Gradient {
    Linear {
        start: Point,
        end: Point,
        stops: Vec<(f32, Color)>,
    },
    Radial {
        center: Point,
        radius: f32,
        stops: Vec<(f32, Color)>,
    },
}

/// Cursor type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    Default,
    Pointer,
    Text,
    Move,
    NotAllowed,
    Grab,
    Grabbing,
    Crosshair,
    ResizeNS,
    ResizeEW,
    ResizeNESW,
    ResizeNWSE,
}

/// Theme type (light/dark)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeType {
    Light,
    Dark,
}

/// Theme preset
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    Default,
    Compact,
    Dark,
    Custom,
}

/// Splitter for resizable panels
#[derive(Debug, Clone)]
pub struct Splitter {
    pub position: f32,
    pub size: f32,
}

/// Splitter state
#[derive(Debug, Clone)]
pub struct SplitterState {
    pub dragging: bool,
    pub position: f32,
}
