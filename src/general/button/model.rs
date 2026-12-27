//! 原按钮数据与复制语义；缓存仅属于本组件，序列化字段不变。
use super::{ButtonConfig, ButtonState};
use crate::core::{
    component::ComponentTransform, layout_props::LayoutProps, style_props::StyleProps,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
// ============================================================================

/// 按钮自定义样式
/// 用于覆盖按钮的默认样式属性
///
/// # 示例
/// ```
/// use xor_ui::{Button, ButtonConfig, ButtonStyle};
///
/// let custom_style = ButtonStyle::new()
///     .size(200.0, 50.0)
///     .border_radius(12.0)
///     .background([0.0, 0.5, 1.0, 1.0]);
///
/// let button = Button::new(ButtonConfig::new("自定义按钮").style(custom_style));
/// ```
pub type ButtonStyle = StyleProps;

// ============================================================================
// 按钮组件
// ============================================================================

/// Ant Design 风格按钮组件
#[derive(Serialize, Deserialize)]
pub struct Button {
    pub config: ButtonConfig,

    // 新的层级坐标系统
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    #[serde(default)]
    pub explicit_size: bool,
    pub size: (f32, f32), // 组件尺寸（本地）

    #[serde(skip, default = "Uuid::new_v4")]
    pub(super) component_id: crate::core::ComponentId,

    // 缓存的测量值（用于 local_bounds 计算）
    #[serde(skip)]
    pub(super) cached_text_width: Option<f32>,
    #[serde(skip)]
    pub(super) cached_icon_width: Option<f32>,
    #[serde(skip)]
    pub(super) cached_content_width: Option<f32>,

    /// 加载动画只随 UiRuntime::tick 的单调时间推进。相位为 [0,1) 圈。
    #[serde(skip)]
    pub(super) loading_start: Option<web_time::Instant>,
    #[serde(skip)]
    pub(super) loading_phase: f32,

    // 兼容层（已废弃，保留用于向后兼容）
    pub state: ButtonState,
    pub hovered: bool,
    pub focused: bool,
    pub clicked: bool,
}

impl Clone for Button {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            transform: self.transform.clone(),
            layout_props: self.layout_props.clone(),
            explicit_size: self.explicit_size,
            size: self.size,
            component_id: Uuid::new_v4(),
            cached_text_width: self.cached_text_width,
            cached_icon_width: self.cached_icon_width,
            cached_content_width: self.cached_content_width,
            loading_start: None,
            loading_phase: 0.,
            state: ButtonState::Default,
            hovered: false,
            focused: false,
            clicked: false,
        }
    }
}

impl std::fmt::Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button")
            .field("config", &self.config)
            .field("transform", &self.transform)
            .field("size", &self.size)
            .field("explicit_size", &self.explicit_size)
            .field("cached_text_width", &self.cached_text_width)
            .field("cached_icon_width", &self.cached_icon_width)
            .field("cached_content_width", &self.cached_content_width)
            .field("state", &self.state)
            .field("hovered", &self.hovered)
            .field("focused", &self.focused)
            .field("clicked", &self.clicked)
            .finish()
    }
}
