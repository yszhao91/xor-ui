//! Canvas 对外数据契约与配置。

use crate::core::{KeyboardEvent, Point, PointerButton, PointerModifiers, Rect, StyleProps};

use super::context_2d::Canvas2DContext;

/// Canvas 产生新外部视口请求时调用。
#[cfg(not(target_arch = "wasm32"))]
pub type CanvasViewportFn = Box<dyn FnMut(CanvasRenderRequest) + Send + 'static>;
/// 浏览器回调可借原页面线程的GPU/Rc所有者，不伪造Send。
#[cfg(target_arch = "wasm32")]
pub type CanvasViewportFn = Box<dyn FnMut(CanvasRenderRequest) + 'static>;

/// 兼容现有场景视口的规范化指针回调。
#[cfg(not(target_arch = "wasm32"))]
pub type CanvasEventFn = Box<dyn FnMut(CanvasPointerEvent) + Send + 'static>;
#[cfg(target_arch = "wasm32")]
pub type CanvasEventFn = Box<dyn FnMut(CanvasPointerEvent) + 'static>;

/// Canvas 完整交互回调。
#[cfg(not(target_arch = "wasm32"))]
pub type CanvasInteractionFn = Box<dyn FnMut(CanvasInteractionEvent) + Send + 'static>;
#[cfg(target_arch = "wasm32")]
pub type CanvasInteractionFn = Box<dyn FnMut(CanvasInteractionEvent) + 'static>;

/// Canvas 每帧绘制回调。
///
/// 回调接收持久的二维绘图上下文。宿主可清空并重新录制命令，也可以只在
/// 数据变化时更新显示列表。
#[cfg(not(target_arch = "wasm32"))]
pub type CanvasDrawFn = Box<dyn FnMut(&mut Canvas2DContext) + Send + 'static>;
#[cfg(target_arch = "wasm32")]
pub type CanvasDrawFn = Box<dyn FnMut(&mut Canvas2DContext) + 'static>;

/// Canvas 作为外部渲染视口时承担的角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasRenderProfile {
    #[default]
    Custom,
    TwoD,
    Scene3D,
    Cad,
    Game,
}

impl CanvasRenderProfile {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Custom => "Custom",
            Self::TwoD => "2D",
            Self::Scene3D => "3D Scene",
            Self::Cad => "CAD",
            Self::Game => "Game",
        }
    }
}

/// 暴露给外部渲染器的逻辑与物理视口。
#[derive(Debug, Clone)]
pub struct CanvasViewport {
    pub id: String,
    pub local_rect: Rect,
    pub world_rect: Rect,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub scale_factor: f32,
    pub profile: CanvasRenderProfile,
}

/// Canvas 在 UI 渲染阶段产生的外部渲染请求。
#[derive(Debug, Clone)]
pub struct CanvasRenderRequest {
    pub viewport: CanvasViewport,
    pub clear_color: Option<[f32; 4]>,
    pub msaa: bool,
    pub sample_count: u32,
}

/// Canvas 指针阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasPointerPhase {
    /// 原Canvas确认指针离开，只清悬停，不结束按键/作者手势。
    Leave,
    Move,
    Down,
    Up,
    Click,
    DoubleClick,
    Wheel,
}

/// 兼容场景、游戏与 CAD 视口的指针事件。
#[derive(Debug, Clone, Copy)]
pub struct CanvasPointerEvent {
    pub phase: CanvasPointerPhase,
    pub world_position: Point,
    pub local_position: Point,
    pub normalized_position: Point,
    pub delta: Point,
    /// 指针事件发生时的组合键快照，用于追加选择和专业视口手势。
    pub modifiers: PointerModifiers,
}

/// Canvas 的完整交互事件。
#[derive(Debug, Clone)]
pub enum CanvasInteractionEvent {
    Pointer {
        pointer: CanvasPointerEvent,
        button: Option<PointerButton>,
        hit_region: Option<String>,
        inside: bool,
    },
    Keyboard(KeyboardEvent),
    FocusChanged(bool),
}

/// Canvas 组件配置。
#[derive(Debug, Clone)]
pub struct CanvasConfig {
    pub id: String,
    pub width: f32,
    pub height: f32,
    pub msaa: bool,
    pub sample_count: u32,
    pub style: StyleProps,
    pub profile: CanvasRenderProfile,
    pub scale_factor: f32,
    pub capture_input: bool,
    pub focusable: bool,
    /// 指针仅悬停移动时是否请求重绘；拖拽始终会重绘。
    pub redraw_on_hover: bool,
    pub show_grid: bool,
    pub show_overlay_label: bool,
    pub draw_placeholder: bool,
    pub render_2d_commands: bool,
    pub max_commands: usize,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self::new(0.0, 0.0)
    }
}

impl CanvasConfig {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            id: "canvas".to_string(),
            width,
            height,
            msaa: false,
            sample_count: 1,
            style: StyleProps::new().size(width, height).border_radius(6.0),
            profile: CanvasRenderProfile::Custom,
            scale_factor: 1.0,
            capture_input: true,
            focusable: true,
            redraw_on_hover: true,
            show_grid: false,
            show_overlay_label: false,
            draw_placeholder: true,
            render_2d_commands: true,
            max_commands: 16_384,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_msaa(mut self, sample_count: u32) -> Self {
        self.msaa = true;
        self.sample_count = sample_count.max(1);
        self
    }

    pub fn without_msaa(mut self) -> Self {
        self.msaa = false;
        self.sample_count = 1;
        self
    }

    pub fn with_background(mut self, color: [f32; 4]) -> Self {
        self.style = self.style.background(color);
        self
    }

    pub fn with_style(mut self, style: StyleProps) -> Self {
        self.style = self.style.merge(style);
        if let Some(width) = self.style.width {
            self.width = width.max(0.0);
        }
        if let Some(height) = self.style.height {
            self.height = height.max(0.0);
        }
        self.style = self.style.size(self.width, self.height);
        self
    }

    pub fn with_profile(mut self, profile: CanvasRenderProfile) -> Self {
        self.profile = profile;
        self
    }

    pub fn with_scale_factor(mut self, scale_factor: f32) -> Self {
        self.scale_factor = scale_factor.max(0.1);
        self
    }

    pub fn with_border_radius(mut self, radius: f32) -> Self {
        self.style = self.style.border_radius(radius.max(0.0));
        self
    }

    pub fn with_grid(mut self, show_grid: bool) -> Self {
        self.show_grid = show_grid;
        self
    }

    pub fn with_overlay_label(mut self, show_overlay_label: bool) -> Self {
        self.show_overlay_label = show_overlay_label;
        self
    }

    pub fn with_placeholder(mut self, draw_placeholder: bool) -> Self {
        self.draw_placeholder = draw_placeholder;
        self
    }

    pub fn with_2d_commands(mut self, render_2d_commands: bool) -> Self {
        self.render_2d_commands = render_2d_commands;
        self
    }

    pub fn with_command_limit(mut self, max_commands: usize) -> Self {
        self.max_commands = max_commands.max(1);
        self
    }

    pub fn capture_input(mut self, capture_input: bool) -> Self {
        self.capture_input = capture_input;
        self
    }

    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn redraw_on_hover(mut self, redraw_on_hover: bool) -> Self {
        self.redraw_on_hover = redraw_on_hover;
        self
    }
}
