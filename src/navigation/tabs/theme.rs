//! 标签外观Token及默认配置。
use super::*;

/// Tabs 组件主题配置（基于 Ant Design Design Tokens）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsTheme {
    // 卡片样式
    pub card_bg: [f32; 4],
    pub card_gutter: f32,
    pub card_height: f32,
    pub card_height_sm: f32,
    pub card_height_lg: f32,
    pub card_padding: (f32, f32),
    pub card_padding_sm: (f32, f32),
    pub card_padding_lg: (f32, f32),

    // 横向标签
    pub horizontal_item_gutter: f32,
    pub horizontal_item_padding: (f32, f32),
    pub horizontal_item_padding_sm: (f32, f32),
    pub horizontal_item_padding_lg: (f32, f32),
    pub horizontal_margin: (f32, f32, f32, f32),

    // 纵向标签
    pub vertical_item_margin: (f32, f32, f32, f32),
    pub vertical_item_padding: (f32, f32),

    // 指示条
    pub ink_bar_color: [f32; 4],

    // 文本颜色
    pub item_color: [f32; 4],
    pub item_hover_color: [f32; 4],
    pub item_active_color: [f32; 4],
    pub item_selected_color: [f32; 4],

    // 字体大小
    pub title_font_size: f32,
    pub title_font_size_sm: f32,
    pub title_font_size_lg: f32,
}

impl Default for TabsTheme {
    fn default() -> Self {
        Self {
            // 卡片样式
            card_bg: [0.0, 0.0, 0.0, 0.02],
            card_gutter: 2.0,
            card_height: 40.0,
            card_height_sm: 32.0,
            card_height_lg: 48.0,
            card_padding: (16.0, 8.0),
            card_padding_sm: (8.0, 4.0),
            card_padding_lg: (16.0, 11.0),

            // 横向标签
            horizontal_item_gutter: 32.0,
            horizontal_item_padding: (0.0, 12.0),
            horizontal_item_padding_sm: (0.0, 8.0),
            horizontal_item_padding_lg: (0.0, 16.0),
            horizontal_margin: (0.0, 0.0, 16.0, 0.0),

            // 纵向标签
            vertical_item_margin: (16.0, 0.0, 0.0, 0.0),
            vertical_item_padding: (24.0, 8.0),

            // 指示条
            ink_bar_color: [0.09, 0.35, 0.85, 1.0], // #1677ff

            // 文本颜色
            item_color: [0.20, 0.25, 0.33, 1.0],
            item_hover_color: [0.25, 0.59, 1.0, 1.0], // #4096ff
            item_active_color: [0.04, 0.35, 0.85, 1.0], // #0958d9
            item_selected_color: [0.09, 0.35, 0.85, 1.0], // #1677ff

            // 字体大小
            title_font_size: 14.0,
            title_font_size_sm: 14.0,
            title_font_size_lg: 16.0,
        }
    }
}
