//! 视图提供标题栏操作，Dock只负责呈现、命中和返回稳定命令，不解释业务。
use super::*;

/// 工具视图标题栏操作；图标沿用统一资源键。
#[derive(Clone, Default)]
pub struct DockHeaderAction {
    pub command: &'static str,
    pub icon: &'static str,
    pub tooltip: &'static str,
    /// 原视图提供的动作来源；Dock只比较身份，不解释会话或领域数据。
    pub source_token: Option<ComponentId>,
}
/// 一次已释放的原标题动作意图；宿主在原执行器中再次验证来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockHeaderCommand {
    pub command: &'static str,
    pub source_token: Option<ComponentId>,
}
pub(super) type HeaderActions = Arc<dyn Fn(&str) -> Vec<DockHeaderAction> + Send + Sync>;

impl DockLayout {
    /// 注册原视图的标题栏操作，不创建新视图、会话或命令执行器。
    pub fn set_header_actions(
        &mut self,
        actions: impl Fn(&str) -> Vec<DockHeaderAction> + Send + Sync + 'static,
    ) {
        self.header_actions = Some(Arc::new(actions));
    }
    /// 由宿主将点击回送至原命令入口。
    pub fn take_header_commands(&mut self) -> Vec<DockHeaderCommand> {
        std::mem::take(&mut self.header_commands)
    }
    pub(super) fn view_header_actions(
        &self,
        tabs: &[PanelTab],
        active: usize,
    ) -> Vec<DockHeaderAction> {
        tabs.get(active)
            .zip(self.header_actions.as_ref())
            .map_or_else(Vec::new, |(tab, actions)| actions(&tab.key))
    }
    pub(super) fn header_reserved_width(&self, panel: DockPanelRef<'_>) -> f32 {
        let common = if self.tab_presentation(panel) == DockTabPresentation::Panel {
            2
        } else {
            0
        };
        let count = common + self.view_header_actions(panel.tabs, panel.active_tab).len();
        if count == 0 {
            0.0
        } else {
            16.0 + count as f32 * 30.0
        }
    }
}
