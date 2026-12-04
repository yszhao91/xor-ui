//! 兼容旧宿主的显式迁移入口；正常v3恢复不调用。
use super::super::*;
impl EditorWorkbench {
    pub fn migrate_default_right_tools(&mut self) {
        self.migrate_workbench_regions();
    }
    pub fn migrate_workbench_regions(&mut self) {
        if let Some(root) = self.dock_layout.root.clone() {
            let _ = self
                .restore_dock_layout_with_policy(root, DockRestorePolicy::Legacy { revision: 2 });
        }
    }
}
