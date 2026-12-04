//! 基础容器组件 - 层级坐标系统版本
//!
//! 提供类似 HTML div 的通用容器，支持：
//! - 层级坐标系统（本地坐标 + 世界坐标）
//! - 自动布局子组件（相对坐标）
//! - 背景色、边框、圆角
//! - Padding 和 Margin
//! - 垂直/水平布局

use super::vertical_overflow::VerticalOverflow;
use crate::core::Overflow;
use crate::core::component::{Component, ComponentContainer, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::{Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

mod api;
mod component;
mod interaction;
mod layout;

// Re-export EventPropagation for backward compatibility

/// 内边距
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Padding {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Padding {
    pub fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

impl Default for Padding {
    fn default() -> Self {
        Self::all(0.0)
    }
}

/// 边框
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Border {
    pub width: f32,
    pub color: [f32; 4],
    pub radius: f32,
}

impl Border {
    pub fn new(width: f32, color: [f32; 4]) -> Self {
        Self {
            width,
            color,
            radius: 0.0,
        }
    }

    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

/// 布局方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutDirection {
    Vertical,
    Horizontal,
}

/// 对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignment {
    Start,
    Center,
    End,
    Stretch,
}

/// 基础容器 - 使用层级坐标系统
pub struct Container {
    // 层级坐标系统
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    // 样式
    pub padding: Padding,
    pub background: Option<[f32; 4]>,
    pub border: Option<Border>,

    // 布局
    pub direction: LayoutDirection,
    pub spacing: f32,
    pub alignment: Alignment,

    // 子组件
    children: Vec<Box<dyn Component>>,
    /// 默认自动滚动；显式 Visible / Hidden 可选择布局溢出策略。
    pub overflow: Overflow,
    scroll: VerticalOverflow,
}

#[cfg(test)]
#[path = "container/tests.rs"]
mod tests;
