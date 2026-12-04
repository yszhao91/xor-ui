//! 工具栏布局与动作模型。
use super::*;

impl Toolbar {
    pub fn new(items: Vec<ToolbarItem>) -> Self {
        Self::with_config(items, ToolbarConfig::default())
    }

    pub fn with_config(items: Vec<ToolbarItem>, config: ToolbarConfig) -> Self {
        let width = Self::measure_width(&items, &config).unwrap_or(0.0).max(1.0);
        let height = config.height;
        Self {
            config,
            items,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            hovered_key: None,
            pressed_key: None,
            clicked_key: None,
            completed_press_key: None,
            focus_id: crate::ComponentId::new_v4(),
            focused_key: None,
            has_focus: false,
            viewport: None,
            tooltips_allowed: true,
            keyboard_hint: false,
        }
    }

    /// 更新原呈现列表，保留仍有效的指针/键盘候选，不改变任何命令作者。
    pub fn set_items(&mut self, items: Vec<ToolbarItem>) {
        if self.items == items {
            return;
        }
        self.items = items;
        let valid = |key: &String| {
            self.items
                .iter()
                .any(|item| item.key == *key && !item.disabled)
        };
        if self.hovered_key.as_ref().is_some_and(|key| !valid(key)) {
            self.hovered_key = None;
        }
        if self.pressed_key.as_ref().is_some_and(|key| !valid(key)) {
            // 原目录失效取消按压；保留本次手势屏障，直到Click或下一轮Down。
            self.completed_press_key = self.pressed_key.take();
        }
        if self.focused_key.as_ref().is_some_and(|key| !valid(key)) {
            self.focused_key = None;
        }
    }
    /// 可视区域以本控件局部坐标给出，父容器仍拥有滚动偏移。
    pub fn set_viewport(&mut self, viewport: Option<Rect>) {
        self.viewport = viewport;
    }
    /// 借用原局部裁剪区；父容器继续拥有滚动与布局。
    pub fn viewport(&self) -> Option<Rect> {
        self.viewport
    }
    /// 只读复用原命中核，不发送事件、不激活、不更新hover或布局。
    /// include_disabled用于辨别可提示的禁用动作，不授权执行。
    pub fn action_key_at_world(&self, point: Point, include_disabled: bool) -> Option<&str> {
        self.transform
            .world_point_to_local(point)
            .and_then(|local| self.item_key_at_local_point(local, include_disabled))
    }
    pub fn focus_id(&self) -> crate::ComponentId {
        self.focus_id
    }
    pub fn focused_key(&self) -> Option<&str> {
        self.focused_key.as_deref()
    }
    /// 只返回本次呈现的索引与矩形，调用方不得作为持久命令身份保存。
    pub fn layout_items(&self) -> Vec<(usize, Rect)> {
        self.item_rects()
    }
    /// 同一原动作准入；搜索确认等复合控件可调用，不另造执行器。
    pub fn invoke_action(&mut self, key: &str) -> bool {
        self.activate_key(key.to_owned()) == EventPropagation::Stop
    }
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(1.0), height.max(1.0));
        self.config.height = height.max(1.0);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.config.gap = gap.max(0.0);
        self.size.0 = Self::measure_width(&self.items, &self.config)
            .unwrap_or(0.0)
            .max(1.0);
        self
    }

    pub fn show_surface(mut self, show: bool) -> Self {
        self.config.show_surface = show;
        self
    }

    pub fn clicked_key(&self) -> Option<&str> {
        self.clicked_key.as_deref()
    }

    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.clicked_key.take()
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.hovered_key.as_deref()
    }

    pub fn set_active(&mut self, key: &str, active: bool) {
        if let Some(item) = self.items.iter_mut().find(|item| item.key == key) {
            item.active = active;
        }
    }

    pub fn set_disabled(&mut self, key: &str, disabled: bool) {
        if let Some(item) = self.items.iter_mut().find(|item| item.key == key) {
            item.disabled = disabled;
        }
    }

    pub(super) fn activate_key(&mut self, key: String) -> EventPropagation {
        let Some(index) = self.items.iter().position(|item| item.key == key) else {
            return EventPropagation::Continue;
        };
        if self.items[index].disabled || !self.supports_action(&self.items[index]) {
            return EventPropagation::Continue;
        }
        // 组头只导出意图，展开状态仍由原Shelf.collapsed更新。
        if self.items[index].kind == ToolbarItemKind::Toggle {
            self.items[index].active = !self.items[index].active;
        }
        self.clicked_key = Some(key);
        EventPropagation::Stop
    }
}
