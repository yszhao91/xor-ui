//! 原所有者的sizing职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentSizeConfig {
    pub height: ComponentHeight,
    pub control_height: ControlHeight,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHeight {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlHeight {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

/// 组件尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Size {
    Small,
    #[default]
    Middle,
    Large,
}

impl Size {
    /// 获取图标与文字之间的间距
    pub fn get_icon_gap(&self) -> f32 {
        match self {
            Size::Small => 4.0,
            Size::Middle => 8.0,
            Size::Large => 8.0,
        }
    }

    /// 获取按钮高度
    pub fn get_button_height(&self) -> f32 {
        match self {
            Size::Small => 24.0,
            Size::Middle => 32.0,
            Size::Large => 40.0,
        }
    }

    /// 获取按钮字体大小
    pub fn get_button_font_size(&self) -> f32 {
        match self {
            Size::Small => 14.0,
            Size::Middle => 14.0,
            Size::Large => 16.0,
        }
    }

    /// 获取按钮水平内边距
    pub fn get_button_padding_x(&self) -> f32 {
        match self {
            Size::Small => 7.0,
            Size::Middle => 15.0,
            Size::Large => 15.0,
        }
    }

    // Input 组件方法
    pub fn get_input_height(&self) -> f32 {
        match self {
            Size::Small => 24.0,
            Size::Middle => 32.0,
            Size::Large => 40.0,
        }
    }

    pub fn get_input_font_size(&self) -> f32 {
        match self {
            Size::Small => 14.0,
            Size::Middle => 14.0,
            Size::Large => 16.0,
        }
    }

    pub fn get_input_padding_x(&self) -> f32 {
        match self {
            Size::Small => 7.0,
            Size::Middle => 11.0,
            Size::Large => 15.0,
        }
    }

    // Switch 组件方法
    pub fn switch_track_width(&self) -> f32 {
        match self {
            Size::Small => 28.0,
            Size::Middle => 44.0,
            Size::Large => 56.0,
        }
    }

    pub fn switch_track_height(&self) -> f32 {
        match self {
            Size::Small => 16.0,
            Size::Middle => 22.0,
            Size::Large => 28.0,
        }
    }

    pub fn switch_handle_size(&self) -> f32 {
        match self {
            Size::Small => 12.0,
            Size::Middle => 18.0,
            Size::Large => 24.0,
        }
    }

    pub fn switch_padding(&self) -> f32 {
        match self {
            Size::Small => 2.0,
            Size::Middle => 2.0,
            Size::Large => 2.0,
        }
    }

    // Space 组件方法
    pub fn space_to_pixels(&self) -> f32 {
        match self {
            Size::Small => 8.0,
            Size::Middle => 16.0,
            Size::Large => 24.0,
        }
    }
}
