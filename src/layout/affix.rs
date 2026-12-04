//! Affix 固钉 - 将元素固定在容器内的指定位置

use crate::core::{
    Component, ComponentTransform, EventPropagation, LayoutProps, Rect, UIRenderContext, UiEvent,
};

#[derive(Debug, Clone, Default)]
pub struct AffixConfig {
    pub offset_top: Option<f32>,
    pub offset_bottom: Option<f32>,
}

/// Affix 固钉组件
///
/// 将子组件固定在容器内的指定位置（顶部或底部）
pub struct Affix {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    child: Option<Box<dyn Component>>,
    offset_top: Option<f32>,
    offset_bottom: Option<f32>,
}

impl Affix {
    /// 创建新的 Affix 组件
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            child: None,
            offset_top: None,
            offset_bottom: None,
        }
    }

    /// 设置距离顶部的偏移
    pub fn offset_top(mut self, offset: f32) -> Self {
        self.offset_top = Some(offset);
        self.offset_bottom = None; // 只能设置一个
        self
    }

    /// 设置距离底部的偏移
    pub fn offset_bottom(mut self, offset: f32) -> Self {
        self.offset_bottom = Some(offset);
        self.offset_top = None; // 只能设置一个
        self
    }

    /// 设置子组件
    pub fn child(mut self, child: Box<dyn Component>) -> Self {
        self.child = Some(child);
        self
    }

    /// 计算布局
    pub fn layout_child(&mut self) {
        if let Some(ref mut child) = self.child {
            let child_bounds = child.local_bounds();
            let child_height = child_bounds.height;

            let y = if let Some(offset) = self.offset_top {
                // 固定在顶部
                offset
            } else if let Some(offset) = self.offset_bottom {
                // 固定在底部
                self.size.1 - child_height - offset
            } else {
                // 默认在顶部
                0.0
            };

            child.transform_mut().set_position(0.0, y);
            let world = self.transform.world_transform;
            child.transform_mut().update_world_transform(&world);
        }
    }

    /// 获取子组件的位置（用于测试）
    pub fn get_child_position(&self) -> Option<(f32, f32)> {
        self.child.as_ref().map(|child| {
            let translation = child.transform().local_transform.translation();
            (translation.0, translation.1)
        })
    }

    pub fn get_child_rect(&self) -> Option<Rect> {
        self.child.as_ref().map(|child| {
            let (x, y) = child.transform().local_transform.translation();
            let bounds = child.local_bounds();
            Rect::new(x, y, bounds.width, bounds.height)
        })
    }
}

impl Component for Affix {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if let Some(child) = &mut self.child {
            visitor(child.as_mut());
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn layout(&mut self) {
        self.layout_child();
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        // 渲染子组件
        if let Some(ref mut child) = self.child {
            child.render(ctx);
        }
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.layout_child();
        self.child
            .as_mut()
            .map_or(EventPropagation::Continue, |child| {
                child.handle_event(ctx, event)
            })
    }
}
