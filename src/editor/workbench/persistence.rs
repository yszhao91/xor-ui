//! 布局纯准备与显式安装分离；失败发生在原树/共享模型变化之前。
use super::*;
mod icons;
mod legacy;
#[cfg(test)]
mod tests;
mod validation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockRestorePolicy {
    Legacy { revision: u32 },
    ExplicitRegions,
}
/// 只属于一次恢复操作的候选；redirects提交后丢弃，不成为位置缓存。
pub struct DockLayoutPreparation {
    pub root: DockNode,
    pub diagnostics: Vec<String>,
    pub node_redirects: Vec<(String, String)>,
}
impl EditorWorkbench {
    pub fn dock_layout_snapshot(&self) -> Option<DockNode> {
        self.dock_layout.root.clone()
    }
    pub fn prepare_dock_layout(
        mut root: DockNode,
        policy: DockRestorePolicy,
    ) -> Result<DockLayoutPreparation, String> {
        validation::validate_structure(&root, policy == DockRestorePolicy::ExplicitRegions)?;
        let mut diagnostics = Vec::new();
        let mut node_redirects = Vec::new();
        if let DockRestorePolicy::Legacy { revision } = policy {
            if revision > 2 {
                return Err(format!("不支持的旧区域修订：{revision}"));
            }
            legacy::migrate(&mut root, &mut diagnostics, &mut node_redirects);
        }
        icons::restore_tab_icons(&mut root);
        Self::validate_dock_layouts([&root])?;
        Ok(DockLayoutPreparation {
            root,
            diagnostics,
            node_redirects,
        })
    }
    /// 宿主纯准备还规范化原console别名，跨root校验看到安装后的真实终端key。
    /// 本方法只读取Profile，不装载候选、不触共享作者或PTY请求。
    pub fn prepare_dock_layout_for_host(
        &self,
        root: DockNode,
        policy: DockRestorePolicy,
    ) -> Result<DockLayoutPreparation, String> {
        let mut prepared = Self::prepare_dock_layout(root, policy)?;
        if self.profile.terminal_enabled {
            let mut candidate = DockLayout::new(Rect::new(0., 0., 0., 0.));
            candidate.root = Some(prepared.root);
            let old = candidate.panel_for_tab("console");
            Self::normalize_terminal_layout(&mut candidate);
            let terminal = candidate.panel_for_tab("terminal");
            prepared.root = candidate.root.ok_or("规范化终端后的候选树为空")?;
            if let (Some(old), Some(terminal)) = (old, terminal)
                && old != terminal
                && prepared.root.find_node(&old).is_none()
            {
                prepared.node_redirects.push((old, terminal));
            }
        }
        Self::validate_dock_layouts([&prepared.root])?;
        Ok(prepared)
    }
    /// 新工作台恢复只读明确角色；旧档必须先显式prepare Legacy。
    pub fn restore_dock_layout(&mut self, root: DockNode) -> Result<(), String> {
        Self::validate_dock_layouts([&root])?;
        self.dock_layout.cancel_active_drag();
        self.dock_layout.show_all_panels();
        self.dock_layout.root = Some(root);
        // 迁移旧布局。仅移除已退役的预览页，其余文档、分组、尺寸与实例身份原样保留。
        self.dock_layout.take_tab_by_key("game");
        self.normalize_terminal_views();
        self.dock_layout.set_bounds(self.dock_bounds());
        self.dock_layout.layout();
        Ok(())
    }
    pub fn restore_dock_layout_with_policy(
        &mut self,
        root: DockNode,
        policy: DockRestorePolicy,
    ) -> Result<Vec<String>, String> {
        let prepared = Self::prepare_dock_layout(root, policy)?;
        self.restore_dock_layout(prepared.root)?;
        Ok(prepared.diagnostics)
    }
    pub fn detached_from_layout(
        &self,
        root: DockNode,
        width: f32,
        height: f32,
    ) -> Result<Self, String> {
        Self::validate_dock_layouts([&root])?;
        Ok(self.detached_with_root(root, width, height))
    }
}

#[cfg(test)]
mod contract_tests;
