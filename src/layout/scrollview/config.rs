use super::*;
/// 滚动方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollDirection {
    Vertical,
    Horizontal,
    Both,
}

/// 滚动条配置
#[derive(Debug, Clone)]
pub struct ScrollBarConfig {
    /// 滚动条宽度
    pub width: f32,
    /// 滚动条颜色
    pub color: [f32; 4],
    /// 滚动条悬停颜色
    pub hover_color: [f32; 4],
    /// 滚动条拖动颜色
    pub active_color: [f32; 4],
    /// 滚动条背景色
    pub track_color: [f32; 4],
    /// 是否始终显示
    pub always_show: bool,
}

impl Default for ScrollBarConfig {
    fn default() -> Self {
        Self {
            width: 8.0,
            color: [0.0, 0.0, 0.0, 0.3],
            hover_color: [0.0, 0.0, 0.0, 0.5],
            active_color: [0.0, 0.0, 0.0, 0.7],
            track_color: [0.0, 0.0, 0.0, 0.05],
            always_show: true,
        }
    }
}

/// ScrollView 配置
#[derive(Debug, Clone)]
pub struct ScrollViewConfig {
    /// 滚动方向
    pub direction: ScrollDirection,
    /// 滚动条配置
    pub scrollbar: ScrollBarConfig,
    /// 是否启用平滑滚动
    pub smooth_scroll: bool,
    /// 滚动速度（像素/滚轮刻度）
    pub scroll_speed: f32,
}

impl Default for ScrollViewConfig {
    fn default() -> Self {
        Self {
            direction: ScrollDirection::Vertical,
            scrollbar: ScrollBarConfig::default(),
            smooth_scroll: false,
            scroll_speed: 40.0,
        }
    }
}
