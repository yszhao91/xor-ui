//! Space 间距

use super::vertical_overflow::VerticalOverflow;
use crate::core::Overflow;
use crate::core::interaction::UiEvent;
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Rect, UIRenderContext};
use crate::core::theme::Size;
use crate::core::{Component, ComponentTransform, EventPropagation};
use serde::{Deserialize, Serialize};

mod api;
mod component;
mod layout;

#[derive(Debug, Clone)]
pub struct SpaceConfig {
    pub direction: SpaceDirection,
    pub size: Size,
    pub align: SpaceAlign,
}

impl Default for SpaceConfig {
    fn default() -> Self {
        Self {
            direction: SpaceDirection::Horizontal,
            size: Size::Small,
            align: SpaceAlign::Start,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpaceDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpaceAlign {
    Start,
    End,
    Center,
    Baseline,
}

/// Space 组件 - 设置组件之间的间距
pub struct Space {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    children: Vec<Box<dyn Component>>,
    direction: SpaceDirection,
    space_size: Size,
    align: SpaceAlign,
    overflow: Overflow,
    scroll: VerticalOverflow,
}

#[derive(Debug, Clone)]
pub struct SpaceCompact {
    pub compact: bool,
}
