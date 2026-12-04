//! 通用命令面板按原职责拆分，沿同一业务状态。
use super::*;

impl CommandPalette {
    pub fn new(items: Vec<CommandPaletteItem>) -> Self {
        Self::with_config(items, CommandPaletteConfig::default())
    }

    pub fn with_config(items: Vec<CommandPaletteItem>, config: CommandPaletteConfig) -> Self {
        let overlay = crate::core::OverlayController::new();
        let owner = overlay.owner();
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            items,
            query: String::new(),
            open: false,
            active_result: 0,
            invoked_action: None,
            overlay: overlay.modal(vec![owner]).close_on_tab(false),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
    pub fn set_items(&mut self, items: Vec<CommandPaletteItem>) {
        self.items = items;
        self.active_result = 0;
    }
    pub fn open(&mut self) {
        self.open = true;
        self.active_result = 0;
    }
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.active_result = 0;
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// 同一模态身份供原 Runtime 在关闭后校验恢复目标。
    pub(crate) fn overlay_id(&self) -> crate::core::OverlayId {
        self.overlay.id()
    }
    pub fn query(&self) -> &str {
        &self.query
    }
    pub fn set_query(&mut self, value: impl Into<String>) {
        self.query = value.into();
        self.active_result = 0;
    }
    pub fn take_invoked_action(&mut self) -> Option<String> {
        self.invoked_action.take()
    }

    pub(super) fn matching_indices(&self) -> Vec<usize> {
        let query = self.query.trim().to_lowercase();
        let mut matches = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let label = item.label.to_lowercase();
                let id = item.action_id.to_lowercase();
                let group = item.group.to_lowercase();
                let score = if query.is_empty() {
                    if item.disabled {
                        2
                    } else if item.shortcut.is_some() {
                        0
                    } else {
                        1
                    }
                } else if label.starts_with(&query) {
                    0
                } else if label.contains(&query) {
                    1
                } else if item
                    .keywords
                    .iter()
                    .any(|value| value.to_lowercase().contains(&query))
                {
                    2
                } else if id.contains(&query) || group.contains(&query) {
                    3
                } else {
                    return None;
                };
                // 首屏沿菜单声明顺序展示常用命令，不让数值叶的字典序占满入口。
                Some((
                    score,
                    if query.is_empty() {
                        String::new()
                    } else {
                        label
                    },
                    index,
                ))
            })
            .collect::<Vec<_>>();
        matches.sort();
        matches
            .into_iter()
            .take(self.config.maximum_visible_results)
            .map(|(_, _, index)| index)
            .collect()
    }

    pub(super) fn panel_rect(&self) -> Rect {
        let rows = self.matching_indices().len().max(1) as f32;
        Rect::new(
            0.0,
            0.0,
            self.config.width,
            SEARCH_HEIGHT + rows * self.config.row_height + FOOTER_HEIGHT,
        )
    }

    pub(super) fn result_at(&self, point: Point) -> Option<usize> {
        if point.y < SEARCH_HEIGHT {
            return None;
        }
        let result = ((point.y - SEARCH_HEIGHT) / self.config.row_height).floor() as usize;
        (result < self.matching_indices().len()).then_some(result)
    }

    pub(super) fn move_active(&mut self, offset: isize) {
        let length = self.matching_indices().len();
        if length == 0 {
            self.active_result = 0;
            return;
        }
        self.active_result =
            (self.active_result as isize + offset).rem_euclid(length as isize) as usize;
    }

    pub(super) fn invoke_active(&mut self) {
        let indices = self.matching_indices();
        let Some(item) = indices
            .get(self.active_result)
            .and_then(|index| self.items.get(*index))
        else {
            return;
        };
        if item.disabled {
            return;
        }
        self.invoked_action = Some(item.action_id.clone());
        self.close();
    }
}
