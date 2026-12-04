//! Anchor 锚点 - 页面内导航组件

use crate::core::{
    Component, ComponentTransform, EventPropagation, LayoutProps, Rect, UIRenderContext, UiEvent,
};

#[derive(Debug, Clone)]
pub struct AnchorConfig {
    pub affix: bool,
    pub bounds: f32,
    pub offset_top: f32,
}

impl Default for AnchorConfig {
    fn default() -> Self {
        Self {
            affix: true,
            bounds: 5.0,
            offset_top: 0.0,
        }
    }
}

/// Anchor 锚点组件
///
/// 用于页面内导航，包含多个锚点链接
pub struct Anchor {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    links: Vec<AnchorLink>,
    affix: bool,
    offset_top: f32,
    link_height: f32,  // 每个链接的高度
    link_spacing: f32, // 链接之间的间距
}

/// 锚点链接
#[derive(Debug, Clone)]
pub struct AnchorLink {
    pub href: String,
    pub title: String,
    pub position: (f32, f32), // 链接的位置
}

impl AnchorLink {
    /// 创建新的锚点链接
    pub fn new(href: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            title: title.into(),
            position: (0.0, 0.0),
        }
    }
}

impl Anchor {
    /// 创建新的 Anchor 组件
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            links: Vec::new(),
            affix: true,
            offset_top: 0.0,
            link_height: 24.0,
            link_spacing: 8.0,
        }
    }

    /// 设置是否固定
    pub fn affix(mut self, affix: bool) -> Self {
        self.affix = affix;
        self
    }

    /// 设置距离顶部的偏移
    pub fn offset_top(mut self, offset: f32) -> Self {
        self.offset_top = offset;
        self
    }

    /// 设置链接高度
    pub fn link_height(mut self, height: f32) -> Self {
        self.link_height = height;
        self
    }

    /// 设置链接间距
    pub fn link_spacing(mut self, spacing: f32) -> Self {
        self.link_spacing = spacing;
        self
    }

    /// 设置锚点链接
    pub fn links(mut self, links: Vec<AnchorLink>) -> Self {
        self.links = links;
        self
    }

    /// 添加单个锚点链接
    pub fn add_link(mut self, link: AnchorLink) -> Self {
        self.links.push(link);
        self
    }

    /// 计算布局
    pub fn layout_links(&mut self) {
        let mut current_y = self.offset_top;

        for link in &mut self.links {
            link.position = (0.0, current_y);
            current_y += self.link_height + self.link_spacing;
        }
    }

    /// 获取所有链接的位置（用于测试）
    pub fn get_link_positions(&self) -> Vec<(f32, f32)> {
        self.links.iter().map(|link| link.position).collect()
    }

    /// 获取链接数量
    pub fn link_count(&self) -> usize {
        self.links.len()
    }
}

impl Component for Anchor {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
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

    fn render_content(&mut self, _ctx: &mut UIRenderContext) {
        // 简化实现：不实际渲染链接文本
        // 在真实实现中，这里会渲染每个链接的文本和样式
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        // Anchor 可以处理点击事件来导航到对应的锚点
        // 简化实现：不处理事件
        EventPropagation::Continue
    }
}
