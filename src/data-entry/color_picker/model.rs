//! 原颜色配置、身份、预设与瞬态状态，序列化合同保留。
use super::*;
pub(super) const DEFAULT_WIDTH: f32 = 164.0;
pub(super) const CONTROL_HEIGHT: f32 = 32.0;
pub(super) const POPUP_GAP: f32 = 4.0;
pub(super) const POPUP_WIDTH: f32 = 288.0;
pub(super) const POPUP_PADDING: f32 = 12.0;
pub(super) const SWATCH_SIZE: f32 = 28.0;
pub(super) const SWATCH_GAP: f32 = 8.0;
pub(super) const SWATCH_COLUMNS: usize = 6;
pub(super) const PREVIEW_SIZE: f32 = 20.0;
pub(super) const ICON_SIZE: f32 = 14.0;

pub(super) const DEFAULT_PRESETS: [[f32; 4]; 18] = [
    [1.0, 0.3019608, 0.30980393, 1.0],
    [0.98039216, 0.6784314, 0.078431375, 1.0],
    [0.32156864, 0.76862746, 0.101960786, 1.0],
    [0.07450981, 0.72156864, 0.76862746, 1.0],
    [0.08627451, 0.46666667, 1.0, 1.0],
    [0.44705883, 0.28235295, 0.9098039, 1.0],
    [0.9254902, 0.20784314, 0.60784316, 1.0],
    [0.0, 0.0, 0.0, 1.0],
    [0.25490198, 0.25490198, 0.25490198, 1.0],
    [0.54901963, 0.54901963, 0.54901963, 1.0],
    [0.8509804, 0.8509804, 0.8509804, 1.0],
    [1.0, 1.0, 1.0, 1.0],
    [1.0, 0.9490196, 0.9490196, 1.0],
    [1.0, 0.9843137, 0.9019608, 1.0],
    [0.9411765, 1.0, 0.9098039, 1.0],
    [0.9019608, 0.9843137, 1.0, 1.0],
    [0.9019608, 0.94509804, 1.0, 1.0],
    [0.95686275, 0.92941177, 1.0, 1.0],
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPickerConfig {
    pub color: [f32; 4],
    pub disabled: bool,
    pub show_alpha: bool,
    #[serde(skip)]
    pub presets: Vec<[f32; 4]>,
}

impl Default for ColorPickerConfig {
    fn default() -> Self {
        Self {
            color: [1.0, 1.0, 1.0, 1.0],
            disabled: false,
            show_alpha: true,
            presets: DEFAULT_PRESETS.to_vec(),
        }
    }
}

impl ColorPickerConfig {
    pub fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            ..Self::default()
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show_alpha(mut self, show_alpha: bool) -> Self {
        self.show_alpha = show_alpha;
        self
    }

    pub fn presets(mut self, presets: impl IntoIterator<Item = [f32; 4]>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorPickerState {
    #[default]
    Normal,
    Hover,
    Focus,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ColorPickerTarget {
    Control,
    Swatch(usize),
    SaturationValue,
    Hue,
    Alpha,
    Confirm,
    Cancel,
}

/// 明确的结束结果，预览与确认分开，宿主可建立单次撤销事务。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorPickerResult {
    Accepted([f32; 4]),
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPicker {
    pub config: ColorPickerConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub is_open: bool,
    #[serde(skip)]
    pub state: ColorPickerState,
    #[serde(skip)]
    pub(super) hovered_target: Option<ColorPickerTarget>,
    #[serde(skip)]
    pub(super) pressed_target: Option<ColorPickerTarget>,
    #[serde(skip)]
    pub(super) selected_swatch: Option<usize>,
    #[serde(skip)]
    pub(super) changed_color: Option<[f32; 4]>,
    #[serde(skip)]
    pub(super) overlay: OverlayController,
    #[serde(skip)]
    pub(super) fields: [crate::Input; 5],
    #[serde(skip)]
    pub(super) result: Option<ColorPickerResult>,
    #[serde(skip)]
    pub(super) drag: Option<ColorPickerTarget>,
    #[serde(skip)]
    pub(super) popup_viewport: Option<(f32, f32)>,
    /// 黑色/灰色没有可恢复色相；保留用户当前色相以允许继续选色。
    #[serde(skip)]
    pub(super) hue: f32,
    #[serde(skip)]
    pub(super) original_color: Option<[f32; 4]>,
}

impl Default for ColorPicker {
    fn default() -> Self {
        Self::new(ColorPickerConfig::default())
    }
}
