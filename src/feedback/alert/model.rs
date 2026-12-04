//! 原 Alert 公开数据合同；字段、serde身份与默认配置保留。
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AlertStyle {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub margin: Option<f32>,
    pub padding: Option<f32>,
    pub border_radius: Option<f32>,
    pub font_size: Option<f32>,
    pub color: Option<[f32; 4]>,
    pub background: Option<[f32; 4]>,
    pub border_color: Option<[f32; 4]>,
    pub border_width: Option<f32>,
    pub icon_color: Option<[f32; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertConfig {
    pub message: String,
    pub description: Option<String>,
    pub semantic_type: SemanticType,
    pub closable: bool,
    pub show_icon: bool,
    pub banner: bool,
    pub style: Option<AlertStyle>,
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            message: String::new(),
            description: None,
            semantic_type: SemanticType::Info,
            closable: false,
            show_icon: true,
            banner: false,
            style: None,
        }
    }
}

/// Alert 警告提示组件 - 使用层级坐标系统
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    // 层级坐标系统
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    pub config: AlertConfig,
    pub closed: bool,
    pub hovered: bool,
}

impl Default for Alert {
    fn default() -> Self {
        Self::new(AlertConfig::default())
    }
}
