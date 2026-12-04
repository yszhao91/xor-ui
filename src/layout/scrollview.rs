//! ScrollView 滚动视图组件
//! 提供专业的滚动容器，支持垂直和水平滚动
//!
//! 使用层级坐标系统：
//! - ScrollView 本身有位置和大小
//! - 内容通过变换矩阵实现滚动（GPU 加速）
//! - 滚动条使用本地坐标绘制

use crate::core::component::{Component, ComponentContainer, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::transform::Transform2D;
use crate::core::{Point, PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use crate::layout::flexbox::FlexBox;
use serde::{Deserialize, Serialize};

mod api;
mod component;
mod config;
mod content;
mod geometry;
mod interaction;
mod offset;
pub use config::{ScrollBarConfig, ScrollDirection, ScrollViewConfig};

/// ScrollView 滚动视图 - 使用层级坐标系统
pub struct ScrollView {
    // 层级坐标系统
    id: crate::core::ComponentId,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32), // 视口大小

    /// 配置
    pub config: ScrollViewConfig,
    /// 内容大小（实际内容的宽高）
    pub content_size: (f32, f32),
    explicit_content_size: Option<(f32, f32)>,
    /// 当前滚动偏移
    pub scroll_offset: Point,
    /// 目标滚动偏移（用于平滑滚动）
    target_scroll_offset: Point,
    /// 是否正在拖动滚动条
    dragging_scrollbar: Option<ScrollBarDrag>,
    /// 滚动条是否悬停
    scrollbar_hover: Option<ScrollBarHover>,
    /// 滚动条显示计时器
    scrollbar_visible_timer: f32,

    // 子组件
    children: Vec<Box<dyn Component>>,
}

#[derive(Debug, Clone, Copy)]
enum ScrollBarDrag {
    Vertical { start_y: f32, start_offset: f32 },
    Horizontal { start_x: f32, start_offset: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollBarHover {
    Vertical,
    Horizontal,
}
