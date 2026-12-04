//! Grid 栅格 - 12列网格布局系统

use super::vertical_overflow::VerticalOverflow;
use crate::core::Overflow;
use crate::core::{
    Component, ComponentTransform, EventPropagation, LayoutProps, Rect, UIRenderContext, UiEvent,
};
use crate::layout::flexbox::FlexBox;
use serde::{Deserialize, Serialize};

mod component;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridAlign {
    Start,
    End,
    Center,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridJustify {
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
}

/// Grid 栅格组件 - 12列网格布局系统
///
/// 每个子组件可以通过 span 属性指定占据的列数（1-12）
pub struct Grid {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    children: Vec<GridItem>,
    columns: usize,
    gap: f32,
    row_gap: f32,
    column_gap: f32,
    overflow: Overflow,
    scroll: VerticalOverflow,
}

/// Grid 子项，包含组件和占据的列数
pub struct GridItem {
    pub component: Box<dyn Component>,
    pub span: usize, // 占据的列数 (1-12)
}

impl Grid {
    fn layout_item_component(
        component: &mut Box<dyn Component>,
        available_width: f32,
        available_height: f32,
    ) {
        if let Some(flexbox) = component.as_any_mut().downcast_mut::<FlexBox>() {
            flexbox.set_available_size(available_width.max(0.0), available_height.max(0.0));
            flexbox.layout_children();
        } else {
            component.layout();
        }
    }

    /// 创建新的 Grid 组件
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            children: Vec::new(),
            columns: 12,
            gap: 0.0,
            row_gap: 0.0,
            column_gap: 0.0,
            overflow: Overflow::Auto,
            scroll: VerticalOverflow::default(),
        }
    }

    /// 显式覆盖默认垂直自动滚动。
    pub fn overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }
    /// 当前实际垂直滚动位置。
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset
    }

    /// 设置列数（默认 12）
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// 设置间距（同时设置行间距和列间距）
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self.row_gap = gap;
        self.column_gap = gap;
        self
    }

    /// 设置行间距
    pub fn row_gap(mut self, gap: f32) -> Self {
        self.row_gap = gap;
        self
    }

    /// 设置列间距
    pub fn column_gap(mut self, gap: f32) -> Self {
        self.column_gap = gap;
        self
    }

    /// 添加子组件
    pub fn children(mut self, items: Vec<GridItem>) -> Self {
        self.children = items;
        self
    }

    /// 添加单个子组件
    pub fn add_child(mut self, component: Box<dyn Component>, span: usize) -> Self {
        self.children.push(GridItem {
            component,
            span: span.max(1),
        });
        self
    }

    /// 计算布局
    pub fn layout_children(&mut self) {
        for _ in 0..2 {
            let had_bar = self.scroll.metrics().is_some();
            self.layout_pass();
            if had_bar == self.scroll.metrics().is_some() {
                break;
            }
        }
    }

    fn layout_pass(&mut self) {
        self.columns = self.columns.max(1);
        let (width, _height) = self.size;
        let width = (width
            - if self.scroll.metrics().is_some() {
                super::vertical_overflow::GUTTER
            } else {
                0.0
            })
        .max(0.0);
        let column_width =
            (width - self.column_gap * (self.columns as f32 - 1.0)) / self.columns as f32;

        let mut current_x = 0.0;
        let mut current_y = 0.0;
        let mut current_col = 0;
        let mut row_height = 0.0f32;

        for item in &mut self.children {
            let span = item.span.clamp(1, self.columns);

            // 如果当前行放不下，换行
            if current_col + span > self.columns {
                current_x = 0.0;
                current_y += row_height + self.row_gap;
                current_col = 0;
                row_height = 0.0;
            }

            // 计算子组件的宽度和位置
            let item_width = column_width * span as f32 + self.column_gap * (span as f32 - 1.0);
            Self::layout_item_component(&mut item.component, item_width, self.size.1);
            let bounds = item.component.local_bounds();
            let item_height = bounds.height;

            // 设置子组件位置
            item.component
                .transform_mut()
                .set_position(current_x, current_y);

            // 更新当前位置
            current_x += item_width + self.column_gap;
            current_col += span;
            row_height = row_height.max(item_height);
        }

        self.scroll.configure(
            self.overflow,
            Rect::new(0.0, 0.0, self.size.0.max(0.0), self.size.1.max(0.0)),
            current_y + row_height,
        );
        let world = self.scroll.world(self.transform.world_transform);
        for item in &mut self.children {
            item.component
                .transform_mut()
                .update_world_transform(&world);
        }
    }

    /// 获取所有子组件的位置（用于测试）
    pub fn get_child_positions(&self) -> Vec<(f32, f32)> {
        self.children
            .iter()
            .map(|item| {
                let translation = item.component.transform().local_transform.translation();
                (translation.0, translation.1)
            })
            .collect()
    }

    pub fn get_child_rects(&self) -> Vec<Rect> {
        self.children
            .iter()
            .map(|item| {
                let (x, y) = item.component.transform().local_transform.translation();
                let bounds = item.component.local_bounds();
                Rect::new(x, y, bounds.width, bounds.height)
            })
            .collect()
    }
}
