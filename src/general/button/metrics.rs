//! 原按钮尺寸与图标间距规则，不改变现有布局。
use crate::core::{Size, Theme};
/// 获取按钮高度
pub(super) fn get_button_height(size: Size, _theme: &Theme) -> f32 {
    match size {
        Size::Small => 24.0,
        Size::Middle => 32.0,
        Size::Large => 40.0,
    }
}

/// 获取按钮字体大小
pub(super) fn get_button_font_size(size: Size) -> f32 {
    match size {
        Size::Small => 14.0,
        Size::Middle => 14.0,
        Size::Large => 16.0,
    }
}

/// 获取按钮水平内边距 (Ant Design 5.x 规范)
pub(super) fn get_button_padding_x(size: Size) -> f32 {
    match size {
        Size::Small => 7.0,   // 修正为 7px
        Size::Middle => 15.0, // 修正为 15px
        Size::Large => 15.0,  // 修正为 15px
    }
}

/// 获取按钮图标间距
pub(super) fn get_button_icon_gap(size: Size) -> f32 {
    match size {
        Size::Small => 4.0,
        Size::Middle => 8.0,
        Size::Large => 8.0,
    }
}
