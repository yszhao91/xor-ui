use super::dimension::Dimension;
use super::vertical_overflow::VerticalOverflow;
use super::{Border, Padding};
use crate::core::Overflow;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::{FlexAlign, LayoutProps};
use crate::core::{Rect, UIRenderContext, UiEvent};
use serde::{Deserialize, Serialize};

mod alignment;
mod api;
mod component;
mod interaction;
mod layout;
mod measure;
mod prepare;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlexDirection {
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlexWrap {
    NoWrap,
    Wrap,
    WrapReverse,
}

pub struct FlexBox {
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub width: Dimension,
    pub height: Dimension,
    pub layout_props: LayoutProps,
    available_size: Option<(f32, f32)>,
    pub direction: FlexDirection,
    pub justify_content: JustifyContent,
    pub align_items: AlignItems,
    pub align_content: AlignContent,
    pub flex_wrap: FlexWrap,
    pub gap: f32,
    pub row_gap: f32,
    pub column_gap: f32,
    pub overflow: Overflow,
    pub padding: Padding,
    pub background: Option<[f32; 4]>,
    pub border: Option<Border>,
    children: Vec<Box<dyn Component>>,
    layout_dirty: bool,
    scroll: VerticalOverflow,
}

#[derive(Clone)]
struct FlexItem {
    index: usize,
    base_width: f32,
    base_height: f32,
    flex_grow: f32,
    flex_shrink: f32,
    flex_basis: f32,
    margin_main_start: f32,
    margin_main_end: f32,
    margin_cross_start: f32,
    margin_cross_end: f32,
    align_self: Option<FlexAlign>,
}

struct ResolvedLine {
    item_indices: Vec<usize>,
    main_sizes: Vec<f32>,
    available_space: f32,
    cross_size: f32,
}

pub type VBox = FlexBox;
pub type HBox = FlexBox;
