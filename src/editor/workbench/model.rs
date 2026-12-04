//! 编辑器工作台的内置参考数据模型。

use xor_ui::core::{KeyCode, SemanticIcon};

mod assets;
mod edit_mode;
mod edit_mode_registry;
mod edit_tool;
mod entity;

pub(super) use assets::AssetFilter;
pub(super) use edit_mode::SceneEditModeStack;
pub use edit_mode::{SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId};
pub(super) use edit_mode_registry::SceneEditModeRegistry;
pub use edit_tool::SceneEditToolDescriptor;
pub use entity::EditorEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneToolMode {
    Select,
    Move,
    Rotate,
    Scale,
    Rect,
    CenterRect,
    Line,
    Ray,
    InfiniteLine,
    RegionSelect,
    Trim,
    Split,
    Extend,
    Offset,
    Polyline,
    Point,
    Circle,
    Circle3Point,
    Arc,
    CenterArc,
    Parabola,
    Hyperbola,
    RationalConic,
    Ellipse,
    Slot,
    Polygon,
    Bezier,
    BSpline,
    EllipticArc,
    ArcSlot,
    ConstructionLine,
    /// 直接源橡皮；追加而非重排已有工具身份。
    Eraser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SceneViewMode {
    TwoD,
    #[default]
    ThreeD,
}

impl SceneToolMode {
    pub(super) const fn is_sketch_tool(self) -> bool {
        !matches!(
            self,
            Self::Select | Self::Move | Self::Rotate | Self::Scale | Self::Eraser
        )
    }

    pub(super) fn shortcut(self) -> &'static str {
        match self {
            Self::Eraser => "E",
            Self::Select => "",
            Self::Move => "W",
            Self::Rotate => "E",
            Self::Scale => "R",
            Self::Rect => "T",
            Self::CenterRect => "",
            Self::Line => "L",
            Self::Polyline => "",
            Self::Point => "P",
            Self::Circle => "C",
            Self::Circle3Point => "",
            Self::Arc => "A",
            Self::CenterArc
            | Self::Ray
            | Self::InfiniteLine
            | Self::RegionSelect
            | Self::Trim
            | Self::Split
            | Self::Extend
            | Self::Offset
            | Self::Parabola
            | Self::Hyperbola
            | Self::RationalConic
            | Self::Ellipse
            | Self::Slot
            | Self::Polygon
            | Self::Bezier
            | Self::BSpline
            | Self::EllipticArc
            | Self::ArcSlot
            | Self::ConstructionLine => "",
        }
    }

    pub(super) fn from_key(key: KeyCode) -> Option<Self> {
        match key {
            KeyCode::Q => Some(Self::Select),
            KeyCode::W => Some(Self::Move),
            KeyCode::E => Some(Self::Rotate),
            KeyCode::R => Some(Self::Scale),
            KeyCode::T => Some(Self::Rect),
            KeyCode::L => Some(Self::Line),
            KeyCode::P => Some(Self::Point),
            KeyCode::C => Some(Self::Circle),
            KeyCode::A => Some(Self::Arc),
            _ => None,
        }
    }

    pub(super) fn i18n_key(self) -> &'static str {
        match self {
            Self::Eraser => "橡皮",
            Self::Select => "editor.tool_select",
            Self::Move => "editor.tool_move",
            Self::Rotate => "editor.tool_rotate",
            Self::Scale => "editor.tool_scale",
            Self::Rect => "editor.tool_rect",
            Self::CenterRect => "中心矩形",
            Self::Line => "线段",
            Self::Ray => "射线",
            Self::InfiniteLine => "无限直线",
            Self::RegionSelect => "区域选择",
            Self::Trim => "裁剪",
            Self::Split => "打断",
            Self::Extend => "延伸",
            Self::Offset => "偏移",
            Self::Polyline => "连续折线",
            Self::Point => "点",
            Self::Circle => "圆",
            Self::Circle3Point => "三点圆",
            Self::Arc => "三点圆弧",
            Self::CenterArc => "圆心圆弧",
            Self::Parabola => "抛物线",
            Self::Hyperbola => "双曲线",
            Self::RationalConic => "加权二次圆锥曲线",
            Self::Ellipse => "椭圆",
            Self::Slot => "直槽",
            Self::Polygon => "正多边形",
            Self::Bezier => "三次 Bezier 曲线",
            Self::BSpline => "B-Spline 曲线",
            Self::EllipticArc => "椭圆弧",
            Self::ArcSlot => "圆弧槽",
            Self::ConstructionLine => "构造线段",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToolbarButtonSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub tooltip_key: &'static str,
    pub command_key: Option<&'static str>,
    pub icon: SemanticIcon,
    pub width: f32,
    pub tool: Option<SceneToolMode>,
}
