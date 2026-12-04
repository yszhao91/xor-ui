//! 标签布局、指示器与动画的稳定配置合同。
use super::*;

/// 指示器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorConfig {
    /// 指示器大小，可以是固定值或基于原始大小的函数
    pub size: IndicatorSize,
    /// 指示器对齐方式
    pub align: IndicatorAlign,
}

impl Default for IndicatorConfig {
    fn default() -> Self {
        Self {
            size: IndicatorSize::Full,
            align: IndicatorAlign::Center,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IndicatorSize {
    /// 完整宽度
    Full,
    /// 固定像素值
    Fixed(f32),
    /// 基于原始宽度的偏移量
    Offset(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IndicatorAlign {
    Start,
    Center,
    End,
}

/// 动画配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimatedConfig {
    /// 指示条动画
    pub ink_bar: bool,
    /// 面板切换动画
    pub tab_pane: bool,
}

impl Default for AnimatedConfig {
    fn default() -> Self {
        Self {
            ink_bar: true,
            tab_pane: false,
        }
    }
}

impl From<bool> for AnimatedConfig {
    fn from(enabled: bool) -> Self {
        Self {
            ink_bar: enabled,
            tab_pane: enabled,
        }
    }
}

/// Tab bar 额外内容
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TabBarExtraContent {
    /// 单个元素（默认在右侧）
    Single(String),
    /// 左右两侧都有元素
    Both {
        left: Option<String>,
        right: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsConfig {
    /// 当前激活的 tab key
    pub active_key: String,
    /// 默认激活的 tab key
    pub default_active_key: Option<String>,
    /// Tab 类型
    pub tab_type: TabType,
    /// Tab 大小
    pub size: Size,
    /// Tab 位置
    pub tab_placement: TabPlacement,
    /// 标签居中展示
    pub centered: bool,
    /// 动画配置
    pub animated: AnimatedConfig,
    /// 自定义指示条
    pub indicator: IndicatorConfig,
    /// 是否隐藏加号图标（editable-card 模式）
    pub hide_add: bool,
    /// tabs 之间的间隙
    pub tab_bar_gutter: Option<f32>,
    /// tab bar 额外内容
    pub tab_bar_extra_content: Option<TabBarExtraContent>,
    /// 被隐藏时是否销毁 DOM 结构
    pub destroy_on_hidden: bool,
    /// 自定义添加按钮图标
    pub add_icon: Option<String>,
    /// 自定义删除按钮图标
    pub remove_icon: Option<String>,
    /// Tab 最小宽度
    pub min_tab_width: Option<f32>,
    /// Tab 最大宽度
    pub max_tab_width: Option<f32>,
}

impl Default for TabsConfig {
    fn default() -> Self {
        Self {
            active_key: String::new(),
            default_active_key: None,
            tab_type: TabType::Line,
            size: Size::Middle,
            tab_placement: TabPlacement::Top,
            centered: false,
            animated: AnimatedConfig::default(),
            indicator: IndicatorConfig::default(),
            hide_add: false,
            tab_bar_gutter: None,
            tab_bar_extra_content: None,
            destroy_on_hidden: false,
            add_icon: None,
            remove_icon: None,
            min_tab_width: None,
            max_tab_width: None,
        }
    }
}
