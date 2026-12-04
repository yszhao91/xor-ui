//! 仅合并已明确同一Sidebar的旧分组；redirects只供本次显隐引用转换。
use super::*;
use crate::core::DockContainerMetadata;

pub(super) fn merge_sidebars(node: &mut DockNode, redirects: &mut Vec<(String, String)>) {
    let DockNode::Split { first, second, .. } = node else {
        return;
    };
    merge_sidebars(first, redirects);
    merge_sidebars(second, redirects);
    fn leaves<'a>(node: &'a DockNode, out: &mut Vec<crate::core::DockPanelRef<'a>>) {
        match node {
            DockNode::Panel { .. } => out.push(node.panel_ref().expect("原Panel")),
            DockNode::Split { first, second, .. } => {
                leaves(first, out);
                leaves(second, out);
            }
        }
    }
    let mut groups = Vec::new();
    leaves(node, &mut groups);
    let Some(first) = groups.first() else {
        return;
    };
    let role = first.container.role.as_deref();
    if !matches!(
        ViewRegion::from_role(role),
        ViewRegion::PrimarySidebar | ViewRegion::SecondarySidebar
    ) || !groups
        .iter()
        .all(|panel| panel.container.role.as_deref() == role)
    {
        return;
    }
    let id = first.id.to_owned();
    let active = first.tabs.get(first.active_tab).map(|tab| tab.key.clone());
    let container: DockContainerMetadata = first.container.clone();
    let tabs = groups
        .iter()
        .flat_map(|panel| panel.tabs.iter().cloned())
        .collect::<Vec<_>>();
    let active_tab = active
        .and_then(|key| tabs.iter().position(|tab| tab.key == key))
        .unwrap_or(0);
    for panel in &groups {
        if panel.id != id {
            redirects.push((panel.id.into(), id.clone()));
        }
    }
    *node = DockNode::Panel {
        id,
        tabs,
        active_tab,
        container,
    };
}
