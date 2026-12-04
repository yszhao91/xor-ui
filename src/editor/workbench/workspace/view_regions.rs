//! 区域只读取原Panel元数据；内容类型、活动页和隐藏状态均不改容器职责。
use super::super::*;
use crate::core::{DockPanelRef, DockTabPresentation};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::editor::workbench) enum ViewRegion {
    Editor,
    PrimarySidebar,
    SecondarySidebar,
    Panel,
    Unassigned,
}
impl ViewRegion {
    pub(in crate::editor::workbench) fn role(self) -> &'static str {
        match self {
            Self::Editor => "xor.workbench.editor",
            Self::PrimarySidebar => "xor.workbench.primary-sidebar",
            Self::SecondarySidebar => "xor.workbench.secondary-sidebar",
            Self::Panel => "xor.workbench.panel",
            Self::Unassigned => "xor.workbench.unassigned",
        }
    }
    pub(in crate::editor::workbench) fn from_role(role: Option<&str>) -> Self {
        match role {
            Some("xor.workbench.editor") => Self::Editor,
            Some("xor.workbench.primary-sidebar") => Self::PrimarySidebar,
            Some("xor.workbench.secondary-sidebar") => Self::SecondarySidebar,
            Some("xor.workbench.panel") => Self::Panel,
            _ => Self::Unassigned,
        }
    }
}
pub(in crate::editor::workbench) fn region(root: &DockNode, key: &str) -> ViewRegion {
    match root {
        DockNode::Panel {
            tabs, container, ..
        } => {
            if tabs.iter().any(|tab| tab.key == key) {
                ViewRegion::from_role(container.role.as_deref())
            } else {
                ViewRegion::Unassigned
            }
        }
        DockNode::Split { first, second, .. } => {
            let first = region(first, key);
            if first != ViewRegion::Unassigned {
                first
            } else {
                region(second, key)
            }
        }
    }
}
pub(in crate::editor::workbench) fn presentation(panel: DockPanelRef<'_>) -> DockTabPresentation {
    match ViewRegion::from_role(panel.container.role.as_deref()) {
        ViewRegion::PrimarySidebar => DockTabPresentation::TitleOnly,
        ViewRegion::SecondarySidebar if panel.tabs.len() <= 1 => DockTabPresentation::TitleOnly,
        ViewRegion::Editor => DockTabPresentation::Document,
        _ => DockTabPresentation::Panel,
    }
}
pub(in crate::editor::workbench) fn presentation_for_profile(
    profile: &EditorWorkbenchProfile,
    panel: DockPanelRef<'_>,
) -> DockTabPresentation {
    if profile.compact_shell {
        presentation(panel)
    } else if matches!(
        ViewRegion::from_role(panel.container.role.as_deref()),
        ViewRegion::PrimarySidebar | ViewRegion::SecondarySidebar
    ) && panel.tabs.len() <= 1
    {
        // 没有外部功能Tab导航的原壳中，多页组必须保留所有原Tab的可见命中。
        DockTabPresentation::TitleOnly
    } else {
        DockTabPresentation::Document
    }
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn view_region(&self, key: &str) -> ViewRegion {
        self.dock_layout
            .root
            .as_ref()
            .map_or(ViewRegion::Unassigned, |root| region(root, key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_multiple_tabs_remain_navigable_in_original_noncompact_shell() {
        for region in [ViewRegion::PrimarySidebar, ViewRegion::SecondarySidebar] {
            for count in [1, 2] {
                let node = DockNode::Panel {
                    id: "original".into(),
                    tabs: (0..count)
                        .map(|index| DockPanelTab::new(index.to_string(), "原Tab"))
                        .collect(),
                    active_tab: count - 1,
                    container: super::super::containers::metadata(region),
                };
                let panel = node.panel_ref().unwrap();
                let profile = EditorWorkbenchProfile::default();
                assert!(!profile.compact_shell);
                assert_eq!(
                    presentation_for_profile(&profile, panel),
                    if count == 1 {
                        DockTabPresentation::TitleOnly
                    } else {
                        DockTabPresentation::Document
                    }
                );
                let compact = EditorWorkbenchProfile {
                    compact_shell: true,
                    ..profile
                };
                assert_eq!(
                    presentation_for_profile(&compact, panel),
                    if region == ViewRegion::PrimarySidebar || count == 1 {
                        DockTabPresentation::TitleOnly
                    } else {
                        DockTabPresentation::Panel
                    }
                );
            }
        }
    }
}
