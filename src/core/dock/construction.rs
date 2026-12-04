//! Dock 构造与宿主渲染器绑定。
use super::*;
impl DockLayout {
    pub fn new(bounds: Rect) -> Self {
        Self {
            interaction_id: Uuid::new_v4(),
            root: None,
            bounds,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::new()
                .min_width(bounds.width)
                .min_height(bounds.height),
            dragging_panel: None,
            pending_tab_drag: None,
            external_drag_preview: None,
            resizing_split: None,
            drop_zones: Vec::new(),
            node_rects: HashMap::new(),
            hidden_panels: Default::default(),
            maximized_panel: None,
            split_handles: HashMap::new(),
            panel_renderer: None,
            content_key_resolver: |key| key,
            tab_presentation_policy: None,
            merge_only_policy: None,
            new_container_policy: None,
            header_hovered: None,
            header_pressed: None,
            header_actions: None,
            header_commands: Vec::new(),
            detach_requests: Vec::new(),
            drag_events: Vec::new(),
        }
    }

    pub fn with_root(mut self, root: DockNode) -> Self {
        self.root = Some(root);
        self
    }

    pub fn with_panel_renderer(mut self, renderer: DockPanelRenderer) -> Self {
        self.panel_renderer = Some(renderer);
        self
    }

    pub fn set_panel_renderer(&mut self, renderer: DockPanelRenderer) {
        self.panel_renderer = Some(renderer);
    }

    /// 标签身份与内容入口分离；同类文件共享渲染器，但保留各自标签/拖动身份。
    pub fn with_content_key_resolver(mut self, resolver: fn(&str) -> &str) -> Self {
        self.content_key_resolver = resolver;
        self
    }

    /// 设置边界
    pub fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
        self.layout_props.min_width = Some(bounds.width);
        self.layout_props.min_height = Some(bounds.height);
    }
}
