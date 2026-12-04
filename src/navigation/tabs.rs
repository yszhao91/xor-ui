//! 可配置标签控件；状态、布局、绘制与输入保持单一合同。

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::Size;
use crate::core::{
    Point, PointerPhase, Rect, SemanticIcon, TextAlign, TextBaseline, Transform2D, UIRenderContext,
    UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

mod config;
mod controls;
mod horizontal;
mod input;
mod layout;
mod model;
mod tab_render;
mod theme;

pub use config::{
    AnimatedConfig, IndicatorAlign, IndicatorConfig, IndicatorSize, TabBarExtraContent, TabsConfig,
};
pub use model::{
    EditAction, MoreProps, MoreTrigger, Tab, TabAnimation, TabBarStyle, TabEvent, TabPlacement,
    TabScrollDirection, TabType,
};
pub use theme::TabsTheme;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tabs {
    pub config: TabsConfig,
    pub tabs: Vec<Tab>,

    // 层级坐标系统
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    pub theme: TabsTheme,
    hovered_tab: Option<usize>,
    hovered_close: Option<usize>,
    /// 指示器动画位置
    indicator_position: f32,
    indicator_width: f32,
    /// 滚动偏移量
    scroll_offset: f32,
    /// 缓存的tab宽度（用于渲染和事件处理一致性）
    cached_tab_widths: Vec<f32>,
}

#[derive(Debug, Clone, Copy)]
struct TabVisualState {
    active: bool,
    hovered: bool,
    disabled: bool,
    index: usize,
}

#[derive(Debug, Clone, Copy)]
struct HorizontalOverflowMetrics {
    overflow: bool,
    tab_start: f32,
    viewport_start: f32,
    viewport_width: f32,
    min_scroll: f32,
    left_control: Rect,
    right_control: Rect,
}

impl Tabs {
    const TAB_BAR_MARGIN: f32 = 16.0;
    const OVERFLOW_CONTROL_WIDTH: f32 = 32.0;

    pub fn new(config: TabsConfig, tabs: Vec<Tab>) -> Self {
        Self {
            config,
            tabs,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
            theme: TabsTheme::default(),
            hovered_tab: None,
            hovered_close: None,
            indicator_position: 0.0,
            indicator_width: 0.0,
            scroll_offset: 0.0,
            cached_tab_widths: Vec::new(),
        }
    }

    pub fn with_theme(mut self, theme: TabsTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn set_bounds(&mut self, bounds: Rect) {
        self.transform.local_transform = Transform2D::translate(bounds.x, bounds.y);
        self.size = (bounds.width, bounds.height);
        self.transform.mark_dirty();
    }

    /// 设置活动的 tab
    pub fn set_active_key(&mut self, key: impl Into<String>) {
        self.config.active_key = key.into();
    }

    /// 添加新 tab
    pub fn add_tab(&mut self, tab: Tab) {
        self.tabs.push(tab);
    }

    /// 移除 tab
    pub fn remove_tab(&mut self, key: &str) -> Option<Tab> {
        if let Some(idx) = self.tabs.iter().position(|t| t.key == key) {
            Some(self.tabs.remove(idx))
        } else {
            None
        }
    }

    /// 获取活动的 tab
    pub fn get_active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.key == self.config.active_key)
    }
}

// 标签保留原Component事件与绘制合同。
impl Component for Tabs {
    impl_component_layout_props!();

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
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.push_clip(Rect::new(0.0, 0.0, self.size.0, self.size.1));
        // 使用本地坐标系统渲染
        match self.config.tab_placement {
            TabPlacement::Top | TabPlacement::Bottom => self.render_horizontal(ctx),
            TabPlacement::Start | TabPlacement::End => self.render_vertical(ctx),
        }
        ctx.pop_clip();
    }

    fn handle_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let previous_hover = (self.hovered_tab, self.hovered_close);
        let previous_scroll = self.scroll_offset;
        let tab_event = self.handle_event_internal(event);
        if previous_hover != (self.hovered_tab, self.hovered_close)
            || (previous_scroll - self.scroll_offset).abs() > f32::EPSILON
        {
            ctx.request_redraw();
        }

        if let Some(tab_event) = tab_event {
            match tab_event {
                TabEvent::Click(key) => {
                    self.config.active_key = key;
                    ctx.request_redraw();
                    EventPropagation::Stop
                }
                TabEvent::Edit(key, action) => {
                    match action {
                        EditAction::Add => {
                            // 添加新 tab 的逻辑由外部处理
                        }
                        EditAction::Remove => {
                            self.remove_tab(&key);
                        }
                    }
                    ctx.request_redraw();
                    EventPropagation::Stop
                }
                _ => EventPropagation::Stop,
            }
        } else {
            EventPropagation::Continue
        }
    }
}
