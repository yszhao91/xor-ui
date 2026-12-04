//! 弹出菜单公开构造与状态接口。
use super::*;
impl ContextMenu {
    pub fn new(items: Vec<ContextMenuItem>) -> Self {
        Self::with_config(items, ContextMenuConfig::default())
    }

    pub fn with_config(items: Vec<ContextMenuItem>, config: ContextMenuConfig) -> Self {
        Self {
            config,
            items,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (1.0, 1.0),
            open: false,
            opening_release_button: None,
            anchor: Point::new(0.0, 0.0),
            trigger_region: None,
            selection_path: Vec::new(),
            focused_depth: 0,
            expanded_depth: 0,
            viewport: None,
            clicked_key: None,
            overlay: OverlayController::new(),
            scroll_offsets: Vec::new(),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(1.0), height.max(1.0));
        self
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        if !open {
            self.clear_transients();
        }
    }

    pub fn open_at(&mut self, point: Point) {
        self.clear_transients();
        self.clicked_key = None;
        self.scroll_offsets.clear();
        self.anchor = point;
        self.trigger_region = None;
        self.open = !self.items.is_empty();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// 下拉触发器附着到同一个菜单；宽度、窗口约束仍由菜单度量负责。
    pub(crate) fn attach_to_trigger(&mut self, trigger: Rect, horizontal: f32, above: bool) {
        let width = self.menu_width_for(&self.items, self.config.menu_width);
        let natural = self.menu_height_for(&self.items);
        let height = self
            .viewport_rect()
            .map_or(natural, |view| natural.min((view.height - 8.0).max(1.0)));
        self.anchor = Point::new(
            trigger.x + (trigger.width - width) * horizontal,
            if above {
                trigger.y - height - 4.0
            } else {
                trigger.bottom() + 4.0
            },
        );
        self.trigger_region = Some(trigger);
    }

    pub(crate) fn interaction_contains_world_point(&self, point: Point) -> bool {
        self.open && self.overlay_bounds().contains(point)
    }

    /// 使用实际弹层几何判断世界点；宿主必须先分发给弹层，再处理底层面板。
    pub fn popup_contains_world_point(&self, point: Point) -> bool {
        self.open
            && self
                .transform
                .world_point_to_local(point)
                .is_some_and(|point| self.inside_menu_area(point))
    }

    pub fn clicked_key(&self) -> Option<&str> {
        self.clicked_key.as_deref()
    }

    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.clicked_key.take()
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.selection_path.first().map(String::as_str)
    }
}
