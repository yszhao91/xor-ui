//! 公开 Dropdown DTO 映射到唯一菜单所有者，不缓存第二份打开/选择路径/滚动状态。
use super::*;

fn menu_item(item: &DropdownItem, selected: Option<&str>) -> ContextMenuItem {
    let mut menu = ContextMenuItem::new(&item.key, &item.label)
        .command(&item.key)
        .disabled(item.disabled)
        .danger(item.danger)
        .checked(selected == Some(item.key.as_str()));
    menu.icon = item.icon;
    menu.children = item
        .children
        .iter()
        .map(|item| menu_item(item, selected))
        .collect();
    menu
}

fn matches_items(
    items: &[DropdownItem],
    menus: &[ContextMenuItem],
    selected: Option<&str>,
) -> bool {
    items.len() == menus.len()
        && items.iter().zip(menus).all(|(item, menu)| {
            item.key == menu.key
                && item.label == menu.label
                && menu.command.as_deref() == Some(item.key.as_str())
                && item.disabled == menu.disabled
                && item.danger == menu.danger
                && item.icon == menu.icon
                && menu.checked == (selected == Some(item.key.as_str()))
                && matches_items(&item.children, &menu.children, selected)
        })
}

impl Dropdown {
    pub(super) fn sync_popup(&mut self) {
        // 公开 items 可直接修改，核对真实树；稳定帧不重复克隆整棵字符串/子菜单。
        if !matches_items(&self.items, &self.popup.items, self.selected_key()) {
            self.popup.items = self
                .items
                .iter()
                .map(|item| menu_item(item, self.selected_key()))
                .collect();
        }
        self.popup.config.menu_width = self.config.menu_width.max(self.size.0);
        self.popup.config.submenu_width = self.config.menu_width;
        self.popup.config.item_height = self.config.item_height;
        self.popup.update_transform(&self.transform.world_transform);
        let (horizontal, above) = match self.config.placement {
            DropdownPlacement::TopLeft => (0.0, true),
            DropdownPlacement::TopCenter => (0.5, true),
            DropdownPlacement::TopRight => (1.0, true),
            DropdownPlacement::BottomLeft => (0.0, false),
            DropdownPlacement::BottomCenter => (0.5, false),
            DropdownPlacement::BottomRight => (1.0, false),
        };
        self.popup
            .attach_to_trigger(self.trigger_rect(), horizontal, above);
        if self.items.is_empty() {
            self.popup.set_open(false);
        }
    }
    pub(super) fn open_popup(&mut self) {
        if !self.items.is_empty() && !self.is_open() {
            // 清除上次命令/瞬态路径，锚点随后由同一菜单的窗口度量推导。
            self.popup.open_at(Point::new(0.0, 0.0));
            self.sync_popup();
        }
    }
    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx) {
        self.popup.set_open(false);
        self.popup.reconcile_runtime_state(ctx);
        ctx.request_redraw();
    }
}
