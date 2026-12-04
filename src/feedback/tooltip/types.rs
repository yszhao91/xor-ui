//! 提示框公开数据、枚举序列化与统一内部状态。
use super::*;

#[derive(Debug, Clone)]
pub struct TooltipConfig {
    pub id: String,
    pub title: String,
    pub placement: TooltipPlacement,
    pub trigger: TooltipTrigger,
    pub show_trigger: bool,
}

impl Default for TooltipConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            placement: TooltipPlacement::Top,
            trigger: TooltipTrigger::Hover,
            show_trigger: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TooltipPlacement {
    Top,
    Left,
    Right,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    LeftTop,
    LeftBottom,
    RightTop,
    RightBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TooltipTrigger {
    Hover,
    Focus,
    Click,
    ContextMenu,
}

#[derive(Debug, Clone)]
pub struct Tooltip {
    pub config: TooltipConfig,
    pub label: String,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub(super) open: bool,
    /// 只在显式模式持有当次文字布局；不改变默认单行配置。
    pub(super) multiline: Option<multiline::MultilineOptions>,
    pub(super) multiline_layout: Option<multiline::MultilineLayout>,
    pub(super) trigger_hovered: bool,
    pub(super) trigger_pressed: bool,
    pub(super) overlay: OverlayController,
    /// 最近一次实际渲染窗口；不新增用户可编辑的放置状态。
    pub(super) viewport: Option<Rect>,
    pub(super) fonts: Option<std::rc::Rc<crate::core::FontSystem>>,
}
