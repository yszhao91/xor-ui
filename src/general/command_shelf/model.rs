//! 工具库检索与呈现状态；外部目录更新保留搜索、分类和滚动。
use super::*;
use crate::core::t;
use crate::data_entry::InputConfig;

impl Default for CommandShelf {
    fn default() -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (320.0, 600.0),
            search: Input::new(InputConfig::new().placeholder(t("workspace.tool_search"))),
            items: Vec::new(),
            search_index: Vec::new(),
            active_commands: HashSet::new(),
            context: String::new(),
            category: None,
            collapsed: HashSet::new(),
            offset: 0.0,
            scrollbar: CollectionScrollbar::default(),
            content: std::cell::RefCell::default(),
            source_revision: 0,
            style_revision: 0,
            active_revision: 0,
            collapsed_revision: 0,
            group_styles: std::collections::HashMap::new(),
            group_style_change: None,
            pressed: None,
            hovered_category: None,
            completed_press: false,
            invoked: None,
        }
    }
}

impl CommandShelf {
    /// 更新同源命令描述；相同投影不清空编辑输入或重新建检索索引。
    pub fn set_items(&mut self, items: Vec<CommandPaletteItem>) {
        if self.items == items {
            return;
        }
        self.reset_category_interaction();
        self.search_index = items
            .iter()
            .map(|item| {
                format!(
                    "{} {} {} {}",
                    item.label,
                    item.group,
                    item.action_id,
                    item.keywords.join(" ")
                )
                .to_lowercase()
            })
            .collect();
        self.items = items;
        let categories = self.categories();
        if self
            .category
            .as_ref()
            .is_some_and(|value| !categories.contains(value))
        {
            self.category = None;
        }
        self.source_revision = self.source_revision.wrapping_add(1);
    }
    /// 选中态由原宿主模式/菜单投影，点击工具库不建立第二个模式所有者。
    pub fn set_active_commands(&mut self, keys: impl IntoIterator<Item = String>) {
        let active = keys.into_iter().collect();
        if self.active_commands != active {
            self.active_commands = active;
            self.active_revision = self.active_revision.wrapping_add(1);
        }
    }
    /// 提示当前编辑上下文，不包含调试版本号。
    pub fn set_context(&mut self, context: impl Into<String>) {
        self.context = context.into();
    }
    /// 保留焦点、检索和滚动，调整到当前 Dock 内容矩形。
    pub fn set_bounds(&mut self, bounds: Rect) {
        let size = (bounds.width.max(0.0), bounds.height.max(0.0));
        if self.size != size
            || self.transform.local_transform != crate::Transform2D::translate(bounds.x, bounds.y)
        {
            self.reset_category_interaction();
        }
        self.transform.set_position(bounds.x, bounds.y);
        self.size = size;
        let rect = self.search_rect();
        self.search.transform.set_position(rect.x, rect.y);
        self.search.set_size(rect.width, rect.height);
        self.search
            .update_transform(&self.transform.world_transform);
    }
    /// 宿主在原执行入口消费动作；取出后立即清空。
    pub fn take_invoked_action(&mut self) -> Option<String> {
        self.invoked.take()
    }
    /// 可用于宿主验收的当前工具目录，不包含本地工具实现。
    pub fn items(&self) -> &[CommandPaletteItem] {
        &self.items
    }
    /// 分类浏览只改变 UI 上下文，搜索仍覆盖全部工具。
    pub fn selected_category(&self) -> Option<&str> {
        self.category.as_deref()
    }
    /// 顶部任务带与侧页可使用同一分类；不重置输入草稿。
    pub fn select_category(&mut self, category: Option<String>) {
        if self.category != category {
            self.reset_category_interaction();
            self.category = category;
            self.offset = 0.0;
        }
    }

    pub(super) fn categories(&self) -> Vec<String> {
        let mut values = Vec::new();
        for item in &self.items {
            let group = item
                .group
                .split(" › ")
                .next()
                .unwrap_or_default()
                .to_string();
            if !values.contains(&group) {
                values.push(group);
            }
        }
        values
    }
    pub(super) fn matching_indices(&self) -> Vec<usize> {
        let query = self.search.value().trim().to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let matches = if query.is_empty() {
                    self.category.as_ref().is_none_or(|category| {
                        item.group.split(" › ").next() == Some(category.as_str())
                    })
                } else {
                    query
                        .split_whitespace()
                        .all(|word| self.search_index[index].contains(word))
                };
                matches.then_some(index)
            })
            .collect()
    }
}
