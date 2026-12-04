//! Select唯一控件状态与默认构造。
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Select {
    pub config: SelectConfig,
    #[serde(skip)]
    pub(super) borderless: bool,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip)]
    pub state: SelectState,
    pub is_open: bool,
    pub selected_indices: Vec<usize>,
    #[serde(skip)]
    pub hovered_index: Option<usize>,
    pub search_text: String,
    #[serde(skip, default = "Uuid::new_v4")]
    pub(super) component_id: crate::core::ComponentId,
    #[serde(skip)]
    pub(super) overlay: OverlayController,
    /// 窗口几何和选项滚动只是瞬时呈现状态，不进入作者选择数据。
    #[serde(skip)]
    pub(super) popup_viewport: Option<(f32, f32)>,
    #[serde(skip)]
    pub(super) popup_scroll_row: usize,
}

impl Default for Select {
    fn default() -> Self {
        Self::new(SelectConfig::default())
    }
}
