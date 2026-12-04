//! Divider 分割线

use crate::core::{
    Rect, UIRenderContext, UiEvent,
    component::{Component, ComponentTransform, EventPropagation},
    layout_props::LayoutProps,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct DividerConfig {
    pub orientation: DividerOrientation,
    pub divider_type: DividerType,
}

impl Default for DividerConfig {
    fn default() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            divider_type: DividerType::Solid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DividerOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DividerType {
    Solid,
    Dashed,
}

// 保留用于向后兼容
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DividerDirection {
    Horizontal,
    Vertical,
}

pub struct Divider {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    orientation: DividerOrientation,
    divider_type: DividerType,
    color: [f32; 4],
    thickness: f32,
    length: f32,
}

impl Divider {
    /// 创建新的 Divider
    pub fn new(length: f32) -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            orientation: DividerOrientation::Horizontal,
            divider_type: DividerType::Solid,
            color: [0.0, 0.0, 0.0, 0.15], // 默认浅灰色
            thickness: 1.0,
            length,
        }
    }

    /// 设置方向
    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 设置类型
    pub fn divider_type(mut self, divider_type: DividerType) -> Self {
        self.divider_type = divider_type;
        self
    }

    /// 设置颜色
    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }

    /// 设置厚度
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// 创建水平分隔线
    pub fn horizontal(length: f32) -> Self {
        Self::new(length).orientation(DividerOrientation::Horizontal)
    }

    /// 创建垂直分隔线
    pub fn vertical(length: f32) -> Self {
        Self::new(length).orientation(DividerOrientation::Vertical)
    }

    /// 创建虚线分隔线
    pub fn dashed(length: f32) -> Self {
        Self::new(length).divider_type(DividerType::Dashed)
    }

    /// 获取实际尺寸（根据方向）
    fn get_size(&self) -> (f32, f32) {
        match self.orientation {
            DividerOrientation::Horizontal => (self.length, self.thickness),
            DividerOrientation::Vertical => (self.thickness, self.length),
        }
    }
}

impl Component for Divider {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        let (width, height) = self.get_size();
        Rect::new(0.0, 0.0, width, height)
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let (width, height) = self.get_size();
        let rect = Rect::new(0.0, 0.0, width, height);

        match self.divider_type {
            DividerType::Solid => {
                // 绘制实线
                ctx.fill_rounded_rect(rect, width, height, 0.0, self.color);
            }
            DividerType::Dashed => {
                // 绘制虚线（使用多个小矩形）
                let dash_length: f32 = 4.0;
                let gap_length: f32 = 4.0;
                let segment_length = dash_length + gap_length;

                match self.orientation {
                    DividerOrientation::Horizontal => {
                        let mut x = 0.0;
                        while x < width {
                            let dash_width = dash_length.min(width - x);
                            let dash_rect = Rect::new(x, 0.0, dash_width, height);
                            ctx.fill_rounded_rect(dash_rect, dash_width, height, 0.0, self.color);
                            x += segment_length;
                        }
                    }
                    DividerOrientation::Vertical => {
                        let mut y = 0.0;
                        while y < height {
                            let dash_height = dash_length.min(height - y);
                            let dash_rect = Rect::new(0.0, y, width, dash_height);
                            ctx.fill_rounded_rect(dash_rect, width, dash_height, 0.0, self.color);
                            y += segment_length;
                        }
                    }
                }
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        // Divider 不处理事件
        EventPropagation::Continue
    }
}
