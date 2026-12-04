//! Sidebar是原容器角色；文档/Chat合入或最后工具锚关闭均不改变资格。
use super::super::*;
use super::view_regions::ViewRegion;
use crate::core::DockPanelRef;
pub(in crate::editor::workbench) fn merge_only(
    _profile: &EditorWorkbenchProfile,
    panel: DockPanelRef<'_>,
) -> bool {
    matches!(
        ViewRegion::from_role(panel.container.role.as_deref()),
        ViewRegion::PrimarySidebar | ViewRegion::SecondarySidebar
    )
}
