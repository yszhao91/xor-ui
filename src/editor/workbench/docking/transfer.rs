//! 原工作台transfer职责叶；不复制作者或布局。
use super::*;
impl EditorWorkbench {
    /// 原外部窗口资格集合的只读投影；只用于同步调用栈事务回滚。
    pub fn external_panel_keys(&self) -> Vec<String> {
        let mut keys = self
            .sidebar_detached_keys
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        keys.sort();
        keys
    }

    /// 恢复原生窗口布局时声明已在外部窗口的面板，侧栏不能隐式复制它们。
    pub fn set_external_panel_keys(&mut self, keys: impl IntoIterator<Item = String>) {
        self.sidebar_detached_keys = keys.into_iter().collect();
    }
    /// 取出由拖拽到停靠区外或“浮动窗口”菜单产生的独立窗口请求。
    pub fn take_detach_requests(&mut self) -> Vec<DockDetachRequest> {
        self.dock_layout.take_detach_requests()
    }

    pub fn prepare_panel_detach(
        &self,
        tab: &DockPanelTab,
        position: Point,
    ) -> Option<DockDetachRequest> {
        self.dock_layout.prepare_panel_detach(tab, position)
    }
    pub fn can_commit_detach_request(&self, request: &DockDetachRequest) -> bool {
        self.dock_layout.can_commit_detach_request(request)
    }
    pub fn commit_detach_request(
        &mut self,
        request: DockDetachRequest,
    ) -> Result<(), Box<DockDetachRequest>> {
        let key = request.tab.key.clone();
        self.dock_layout.commit_detach_request(request)?;
        self.sidebar_detached_keys.insert(key);
        Ok(())
    }
    pub fn cancel_detach_request(&mut self, request: DockDetachRequest) {
        self.dock_layout.cancel_detach_request(request);
    }
    pub fn take_panel_instance(&mut self, tab: &DockPanelTab) -> Option<DockPanelTab> {
        let removed = self.dock_layout.take_tab_by_instance(tab)?;
        self.sidebar_detached_keys.insert(removed.key.clone());
        Some(removed)
    }

    /// 取出标签拖动事件，由 Xor 等宿主协调跨原生窗口停靠。
    pub fn take_dock_drag_events(&mut self) -> Vec<DockDragEvent> {
        self.dock_layout.take_drag_events()
    }

    pub fn preview_external_panel_drag(&mut self, tab: DockPanelTab, point: Point) -> bool {
        self.dock_layout.preview_external_drag(tab, point)
    }

    pub fn clear_external_panel_drag_preview(&mut self) -> bool {
        self.dock_layout.clear_external_drag_preview()
    }

    pub fn cancel_panel_drag(&mut self) -> bool {
        self.dock_layout.cancel_active_drag()
    }

    pub fn dock_external_panel(&mut self, tab: DockPanelTab, point: Point) -> bool {
        let key = tab.key.clone();
        let attached = self.dock_layout.dock_external_tab(tab, point);
        if attached {
            self.sidebar_detached_keys.remove(&key);
        }
        attached
    }

    pub fn take_panel(&mut self, tab_key: &str) -> Option<DockPanelTab> {
        self.dock_layout.cancel_active_drag();
        let tab = self.dock_layout.take_tab_by_key(tab_key);
        if tab.is_some() {
            self.sidebar_detached_keys.insert(tab_key.into());
        }
        tab
    }

    pub fn all_panels(&self) -> Vec<DockPanelTab> {
        self.dock_layout.all_tabs()
    }

    /// 激活已经存在的面板页签，不负责创建或解释面板业务语义。
    pub fn activate_panel_tab(&mut self, panel_key: &str) -> bool {
        self.dock_layout.activate_tab_by_key(panel_key)
    }

    /// 当前原Tab所属容器快照，仅用于单次宿主转移资格。
    pub fn panel_container_for_tab(&self, key: &str) -> Option<crate::core::DockContainerMetadata> {
        let id = self.dock_layout.panel_for_tab(key)?;
        Some(self.dock_layout.panel(&id)?.container.clone())
    }
    pub fn reattach_panel_in_container(
        &mut self,
        tab: DockPanelTab,
        container: crate::core::DockContainerMetadata,
    ) -> Result<bool, String> {
        self.reattach_panels_in_containers(vec![(tab, container)])
    }
    /// 新建/兼容提供者入口；实际原生转移使用带container方法。
    pub fn reattach_panel(&mut self, tab: DockPanelTab) -> bool {
        let region = self.default_region_for_new_view(&tab.key);
        self.reattach_panel_in_container(tab, workspace::containers::metadata(region))
            .unwrap_or(false)
    }
}
