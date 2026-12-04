//! 原所有者的fonts职责；复用同一模型和执行合同。
use super::*;

/// 字体配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    pub family: String,
    pub size: HashMap<FontSize, f32>,
    pub weight: HashMap<FontWeight, i32>,
    pub line_height: f32,
    pub letter_spacing: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontSize {
    /// 12px - 辅助文本
    Micro,
    /// 14px - 正文
    Small,
    /// 14px - 正文
    Base,
    /// 16px - 标题
    Large,
    /// 20px - 标题
    Title,
    /// 24px - 标题
    Heading,
    /// 30px - 标题
    Display,
    /// 38px - 标题
    Giant,
}

impl FontSize {
    pub fn value(&self) -> f32 {
        match self {
            FontSize::Micro => 12.0,
            FontSize::Small => 14.0,
            FontSize::Base => 14.0,
            FontSize::Large => 16.0,
            FontSize::Title => 20.0,
            FontSize::Heading => 24.0,
            FontSize::Display => 30.0,
            FontSize::Giant => 38.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontWeight {
    Light,
    Normal,
    Medium,
    Semibold,
    Bold,
}

impl FontWeight {
    pub fn value(&self) -> i32 {
        match self {
            FontWeight::Light => 300,
            FontWeight::Normal => 400,
            FontWeight::Medium => 500,
            FontWeight::Semibold => 600,
            FontWeight::Bold => 700,
        }
    }
}

impl FontConfig {
    /// 创建默认字体配置
    pub fn default_config() -> Self {
        let mut size = HashMap::new();
        size.insert(FontSize::Micro, 12.0);
        size.insert(FontSize::Small, 14.0);
        size.insert(FontSize::Base, 14.0);
        size.insert(FontSize::Large, 16.0);
        size.insert(FontSize::Title, 20.0);
        size.insert(FontSize::Heading, 24.0);
        size.insert(FontSize::Display, 30.0);
        size.insert(FontSize::Giant, 38.0);

        let mut weight = HashMap::new();
        weight.insert(FontWeight::Light, 300);
        weight.insert(FontWeight::Normal, 400);
        weight.insert(FontWeight::Medium, 500);
        weight.insert(FontWeight::Semibold, 600);
        weight.insert(FontWeight::Bold, 700);

        Self {
            family: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif".to_string(),
            size,
            weight,
            line_height: 1.571_428_5,
            letter_spacing: 0.0,
        }
    }
}

/// Font family
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontFamily {
    SansSerif,
    Serif,
    Monospace,
    Custom(String),
}

/// Text style configuration
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub font_family: FontFamily,
    pub font_size: f32,
    pub font_weight: FontWeight,
    pub color: Color,
    pub line_height: f32,
}
