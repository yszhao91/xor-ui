//! 原源保留直到目的接纳；单次请求只携带资格，不持有第二作者或树快照。
use super::*;

#[derive(Debug)]
pub(super) struct DockDetachOrigin {
    pub(super) panel_id: String,
    pub(super) tab_instance: ComponentId,
    pub(super) container: DockContainerMetadata,
}
impl DockLayout {
    /// 原跨窗拖动只读冻结同一Tab来源；调用方复用宿主原pending，不创建第二队列。
    pub fn prepare_panel_detach(
        &self,
        tab: &PanelTab,
        position: Point,
    ) -> Option<DockDetachRequest> {
        let id = self.panel_for_tab(&tab.key)?;
        let panel = self.panel(&id)?;
        let current = panel
            .tabs
            .iter()
            .find(|current| current.key == tab.key && current.instance_id() == tab.instance_id())?;
        Some(DockDetachRequest {
            tab: current.clone(),
            container: panel.container.clone(),
            screen_position: position,
            origin: DockDetachOrigin {
                panel_id: id,
                tab_instance: current.instance_id(),
                container: panel.container.clone(),
            },
        })
    }
    /// 复核原UI实例与来源容器；重排/旁支split可保留，换容器或同key重开失效。
    pub fn can_commit_detach_request(&self, request: &DockDetachRequest) -> bool {
        if request.container != request.origin.container
            || request.tab.instance_id() != request.origin.tab_instance
        {
            return false;
        }
        self.panel(&request.origin.panel_id).is_some_and(|panel| {
            panel.container == &request.origin.container
                && panel.tabs.iter().any(|tab| {
                    tab.instance_id() == request.origin.tab_instance && tab.key == request.tab.key
                })
        })
    }
    /// 目的已隐藏创建成功后，才移出原Tab；失效请求完整返回，不覆盖新实例。
    pub fn commit_detach_request(
        &mut self,
        request: DockDetachRequest,
    ) -> Result<(), Box<DockDetachRequest>> {
        if !self.can_commit_detach_request(&request) {
            return Err(Box::new(request));
        }
        let index = self.panel(&request.origin.panel_id).and_then(|panel| {
            panel
                .tabs
                .iter()
                .position(|tab| tab.instance_id() == request.origin.tab_instance)
        });
        let Some(index) = index else {
            return Err(Box::new(request));
        };
        let Some(root) = self.root.take() else {
            return Err(Box::new(request));
        };
        let (root, tab) = Self::remove_tab_from_tree(root, &request.origin.panel_id, index);
        self.root = root;
        if tab.is_none() {
            return Err(Box::new(request));
        }
        self.compute_layout();
        Ok(())
    }
    /// 取消未接纳资格无需回滚：源Tab一直由原树持有，用户已关闭的实例不重造。
    pub fn cancel_detach_request(&mut self, _request: DockDetachRequest) {}
    /// 单次转移只取出相同运行时Tab实例，不能把旧key解释成新开的页面。
    pub fn take_tab_by_instance(&mut self, tab: &PanelTab) -> Option<PanelTab> {
        let id = self.panel_for_tab(&tab.key)?;
        if !self
            .panel(&id)?
            .tabs
            .iter()
            .any(|current| current.key == tab.key && current.instance_id() == tab.instance_id())
        {
            return None;
        }
        self.take_tab_by_key(&tab.key)
    }
}
