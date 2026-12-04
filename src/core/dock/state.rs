//! Dock 实例与交互数据定义；行为分属各叶模块。
use super::*;
pub struct DockLayout {
    pub(super) interaction_id: ComponentId,
    pub root: Option<DockNode>,
    pub bounds: Rect,
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,

    // 拖拽状态
    pub(super) dragging_panel: Option<DraggingPanel>,
    pub(super) pending_tab_drag: Option<PendingTabDrag>,
    pub(super) external_drag_preview: Option<ExternalDragPreview>,
    pub(super) resizing_split: Option<ResizingSplit>,
    pub(super) drop_zones: Vec<DockZone>,

    // 节点位置缓存
    pub(super) node_rects: HashMap<String, Rect>,
    pub(super) hidden_panels: std::collections::HashSet<String>,
    pub(super) maximized_panel: Option<String>,
    pub(super) split_handles: HashMap<String, SplitHandle>,
    pub(super) panel_renderer: Option<DockPanelRenderer>,
    pub(super) content_key_resolver: fn(&str) -> &str,
    pub(super) tab_presentation_policy: Option<presentation_policy::DockTabPresentationPolicy>,
    pub(super) new_container_policy: Option<container::DockNewContainerPolicy>,
    pub(super) merge_only_policy: Option<merge_policy::DockMergeOnlyPolicy>,
    pub(super) header_hovered: Option<(String, usize)>,
    pub(super) header_pressed: Option<HeaderPress>,
    pub(super) header_actions: Option<header_commands::HeaderActions>,
    pub(super) header_commands: Vec<DockHeaderCommand>,
    pub(super) detach_requests: Vec<DockDetachRequest>,
    pub(super) drag_events: Vec<DockDragEvent>,
}

#[derive(Debug, Clone)]
pub(super) struct DraggingPanel {
    pub(super) source_node_id: String,
    pub(super) tab_index: usize,
    pub(super) tab: PanelTab,
    pub(super) current_pos: Point,
    pub(super) preview_container: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct PendingTabDrag {
    pub(super) source_node_id: String,
    pub(super) drag_start: Point,
    pub(super) tab_key: String,
    pub(super) tab_instance: ComponentId,
}

#[derive(Debug, Clone)]
pub(super) struct ExternalDragPreview {
    pub(super) tab: PanelTab,
    pub(super) current_pos: Point,
    pub(super) preview_container: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct SplitHandle {
    pub(super) rect: Rect,
    pub(super) direction: SplitDirection,
    pub(super) bounds: Rect,
}

#[derive(Debug, Clone)]
pub(super) struct ResizingSplit {
    pub(super) node_id: String,
    pub(super) direction: SplitDirection,
    pub(super) bounds: Rect,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct DockTabLayout {
    pub(super) index: usize,
    pub(super) tab_rect: Rect,
    pub(super) close_rect: Option<Rect>,
}

/// 原标题按钮按压目标；仅保存交互资格，业务命令仍归原队列。
#[derive(Clone, PartialEq)]
pub(super) struct HeaderPress {
    pub(super) panel: String,
    pub(super) tab: String,
    pub(super) tab_instance: Option<ComponentId>,
    pub(super) container: DockContainerMetadata,
    pub(super) command: &'static str,
    pub(super) source_token: Option<ComponentId>,
    pub(super) bounds: Rect,
    pub(super) panel_bounds: Rect,
    pub(super) maximized: bool,
}
