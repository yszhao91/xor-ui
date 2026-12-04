//! Canvas retained-mode 组件实现。

use crate::core::{
    Component, ComponentId, ComponentTransform, EventCtx, EventPropagation, FocusRegistration,
    KeyboardEventType, LayoutProps, Point, PointerButton, PointerPhase, Rect, TextAlign,
    TextBaseline, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;

use super::context_2d::Canvas2DContext;
use super::types::{
    CanvasConfig, CanvasDrawFn, CanvasEventFn, CanvasInteractionEvent, CanvasInteractionFn,
    CanvasPointerEvent, CanvasPointerPhase, CanvasRenderProfile, CanvasRenderRequest,
    CanvasViewport, CanvasViewportFn,
};
use super::wheel::normalized_wheel_delta;

/// Canvas 选择框的可视化与手势语义。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CanvasSelectionMarqueeMode {
    #[default]
    Disabled,
    WindowOnly,
    WindowAndCrossing,
}

/// 可同时承载 xor-ui 2D 显示列表和宿主外部渲染器的画布。
pub struct Canvas {
    component_id: ComponentId,
    config: CanvasConfig,
    transform: ComponentTransform,
    pub layout_props: LayoutProps,
    context_2d: Canvas2DContext,
    viewport_fn: Option<CanvasViewportFn>,
    event_fn: Option<CanvasEventFn>,
    interaction_fn: Option<CanvasInteractionFn>,
    draw_fn: Option<CanvasDrawFn>,
    last_render_request: Option<CanvasRenderRequest>,
    last_pointer_event: Option<CanvasPointerEvent>,
    last_hit_region: Option<String>,
    pointer_inside: bool,
    pointer_down: bool,
    active_pointer_button: Option<PointerButton>,
    selection_marquee_mode: CanvasSelectionMarqueeMode,
    selection_marquee: Option<(Point, Point)>,
}

impl Canvas {
    pub fn new(config: CanvasConfig) -> Self {
        let command_limit = config.max_commands;
        Self {
            component_id: ComponentId::new_v4(),
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            context_2d: Canvas2DContext::new(command_limit),
            viewport_fn: None,
            event_fn: None,
            interaction_fn: None,
            draw_fn: None,
            last_render_request: None,
            last_pointer_event: None,
            last_hit_region: None,
            pointer_inside: false,
            pointer_down: false,
            active_pointer_button: None,
            selection_marquee_mode: CanvasSelectionMarqueeMode::Disabled,
            selection_marquee: None,
        }
    }

    pub fn component_id(&self) -> ComponentId {
        self.component_id
    }

    pub fn id(&self) -> &str {
        &self.config.id
    }

    pub fn config(&self) -> &CanvasConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut CanvasConfig {
        &mut self.config
    }

    pub fn context_2d(&self) -> &Canvas2DContext {
        &self.context_2d
    }

    pub fn context_2d_mut(&mut self) -> &mut Canvas2DContext {
        &mut self.context_2d
    }

    pub fn set_viewport_fn(&mut self, viewport_fn: CanvasViewportFn) {
        self.viewport_fn = Some(viewport_fn);
    }

    pub fn clear_viewport_fn(&mut self) {
        self.viewport_fn = None;
    }

    pub fn set_event_fn(&mut self, event_fn: CanvasEventFn) {
        self.event_fn = Some(event_fn);
    }

    pub fn clear_event_fn(&mut self) {
        self.event_fn = None;
    }

    pub fn set_interaction_fn(&mut self, interaction_fn: CanvasInteractionFn) {
        self.interaction_fn = Some(interaction_fn);
    }

    pub fn clear_interaction_fn(&mut self) {
        self.interaction_fn = None;
    }

    pub fn set_draw_fn(&mut self, draw_fn: CanvasDrawFn) {
        self.draw_fn = Some(draw_fn);
    }

    pub fn clear_draw_fn(&mut self) {
        self.draw_fn = None;
    }

    pub fn width(&self) -> f32 {
        self.config.width
    }

    pub fn height(&self) -> f32 {
        self.config.height
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.config.width = width.max(0.0);
        self.config.height = height.max(0.0);
        self.config.style = self
            .config
            .style
            .size(self.config.width, self.config.height);
    }

    pub fn pixel_size(&self) -> (u32, u32) {
        (
            (self.config.width * self.config.scale_factor)
                .round()
                .max(1.0) as u32,
            (self.config.height * self.config.scale_factor)
                .round()
                .max(1.0) as u32,
        )
    }

    pub fn viewport(&self) -> CanvasViewport {
        let local_rect = self.local_bounds();
        let world_rect = self.transform.local_rect_to_world(local_rect);
        let (pixel_width, pixel_height) = self.pixel_size();
        CanvasViewport {
            id: self.config.id.clone(),
            local_rect,
            world_rect,
            pixel_width,
            pixel_height,
            scale_factor: self.config.scale_factor,
            profile: self.config.profile,
        }
    }

    pub fn render_request(&self) -> CanvasRenderRequest {
        CanvasRenderRequest {
            viewport: self.viewport(),
            clear_color: self.config.style.background,
            msaa: self.config.msaa,
            sample_count: self.config.sample_count,
        }
    }

    pub fn last_viewport(&self) -> Option<CanvasViewport> {
        self.last_render_request
            .as_ref()
            .map(|request| request.viewport.clone())
    }

    pub fn last_render_request(&self) -> Option<CanvasRenderRequest> {
        self.last_render_request.clone()
    }

    pub fn last_pointer_event(&self) -> Option<CanvasPointerEvent> {
        self.last_pointer_event
    }

    /// 在宿主手动更新布局后同步事件命中的视口，不触发外部渲染回调。
    pub fn synchronize_interaction_viewport(&mut self) {
        self.last_render_request = Some(self.render_request());
    }

    pub fn last_hit_region(&self) -> Option<&str> {
        self.last_hit_region.as_deref()
    }

    pub fn is_pointer_inside(&self) -> bool {
        self.pointer_inside
    }

    pub fn is_pointer_down(&self) -> bool {
        self.pointer_down
    }

    /// 启用选择工具的屏幕空间框选覆盖层；绘图工具应关闭该覆盖层。
    pub fn set_selection_marquee_enabled(&mut self, enabled: bool) {
        self.set_selection_marquee_mode(if enabled {
            CanvasSelectionMarqueeMode::WindowAndCrossing
        } else {
            CanvasSelectionMarqueeMode::Disabled
        });
    }

    /// 设置窗口/交叉框选覆盖层语义。
    pub fn set_selection_marquee_mode(&mut self, mode: CanvasSelectionMarqueeMode) {
        self.selection_marquee_mode = mode;
        if mode == CanvasSelectionMarqueeMode::Disabled {
            self.selection_marquee = None;
        }
    }
}

#[path = "component/painting.rs"]
mod painting;
#[path = "component/pointer.rs"]
mod pointer;

#[path = "component/component_contract.rs"]
mod component_contract;
