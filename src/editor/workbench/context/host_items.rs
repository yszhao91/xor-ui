//! 宿主按区域发布动态菜单；领域规则不进入通用工作台。

use super::*;

impl EditorWorkbench {
    /// 宿主可选择在输入同步后生成菜单，避免菜单使用前一帧的选区。
    pub fn set_host_managed_context_menu(&self, enabled: bool) -> bool {
        self.with_state(|state| {
            let changed = state.host_managed_context_menu != enabled;
            state.host_managed_context_menu = enabled;
            if !enabled {
                state.context_menu_request = None;
            }
            changed
        })
    }

    /// 返回区域、工作台局部坐标和是否命中区域内对象。领域规则由宿主解释。
    pub fn take_context_menu_request(&self) -> Option<(EditorContextArea, Point, bool)> {
        self.with_state(|state| state.context_menu_request.take())
    }

    /// 返回右击实际对象标识，勾选显示与该目标驱动的批量切换保持一致。
    pub fn context_target_entity_id(&self) -> Option<String> {
        match self.context_target.as_ref()? {
            WorkbenchContextTarget::Hierarchy(id) | WorkbenchContextTarget::Inspector(id) => {
                Some(id.clone())
            }
            WorkbenchContextTarget::Scene(id) => id.clone(),
            _ => None,
        }
    }

    /// 发布一次请求的菜单；不改变选区，也不替代其他产品的静态菜单策略。
    pub fn open_host_context_menu(&mut self, point: Point, items: Vec<ContextMenuItem>) {
        // 保留弹出层控制器身份，反复打开不会丢失旧 overlay 的关闭责任。
        self.context_menu.items = items;
        self.context_menu.config = xor_ui::ContextMenuConfig {
            menu_width: 280.0,
            submenu_width: 264.0,
            trigger_on_right_click: false,
            ..Default::default()
        };
        self.context_menu.size = self.size;
        self.context_menu
            .update_transform(&self.transform.world_transform);
        self.context_menu.open_at(point);
    }

    /// 替换指定区域的菜单贡献；相同内容不制造额外状态更新。
    pub fn set_context_menu_items(
        &self,
        area: EditorContextArea,
        items: Vec<ContextMenuItem>,
    ) -> bool {
        self.with_state(|state| {
            if state
                .context_menu_items
                .get(&area)
                .is_some_and(|old| same_items(old, &items))
            {
                return false;
            }
            state.context_menu_items.insert(area, items);
            true
        })
    }
}

fn same_items(a: &[ContextMenuItem], b: &[ContextMenuItem]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            a.key == b.key
                && a.command == b.command
                && a.label == b.label
                && a.shortcut == b.shortcut
                && a.icon == b.icon
                && a.disabled == b.disabled
                && a.danger == b.danger
                && a.checked == b.checked
                && a.separator == b.separator
                && same_items(&a.children, &b.children)
        })
}
