//! 旧格式仅按发布骨架一次解释；未知叶保留原树和Tab，不从内容前缀猜角色。
use super::*;
use crate::core::SplitDirection;
use workspace::{containers::metadata, view_regions::ViewRegion};
mod merge;

pub(super) fn migrate(
    root: &mut DockNode,
    diagnostics: &mut Vec<String>,
    redirects: &mut Vec<(String, String)>,
) {
    let published = matches!(root,DockNode::Split{id,direction:SplitDirection::Horizontal,first,second,..}
        if id=="root" && matches!(first.as_ref(),DockNode::Split{id,direction:SplitDirection::Horizontal,first:left,second:center,..}
            if id=="left_right" && left.find_node("hierarchy").is_some() && center.find_node("scene").is_some()) && second.find_node("inspector").is_some());
    if published {
        if let DockNode::Split { first, second, .. } = root {
            if let DockNode::Split {
                first: left,
                second: center,
                ..
            } = first.as_mut()
            {
                assign(left, ViewRegion::PrimarySidebar, diagnostics);
                assign_center(center, diagnostics);
            }
            assign(second, ViewRegion::SecondarySidebar, diagnostics);
        }
    } else if let DockNode::Split {
        id,
        direction: SplitDirection::Horizontal,
        first,
        second,
        ..
    } = root
        && id == "left_right"
        && first.find_node("hierarchy").is_some()
        && second.find_node("scene").is_some()
    {
        assign(first, ViewRegion::PrimarySidebar, diagnostics);
        assign_center(second, diagnostics);
    } else if let DockNode::Split {
        id,
        direction: SplitDirection::Horizontal,
        first,
        second,
        ..
    } = root
        && id == "root"
        && first.find_node("scene").is_some()
        && second.find_node("inspector").is_some()
    {
        assign_center(first, diagnostics);
        assign(second, ViewRegion::SecondarySidebar, diagnostics);
    } else if matches!(root,DockNode::Panel{id,..} if id=="scene") {
        assign(root, ViewRegion::Editor, diagnostics);
    }
    assign(root, ViewRegion::Unassigned, diagnostics);
    merge::merge_sidebars(root, redirects);
}
fn assign_center(node: &mut DockNode, diagnostics: &mut Vec<String>) {
    if let DockNode::Split {
        id,
        direction: SplitDirection::Vertical,
        first,
        second,
        ..
    } = node
        && id == "center"
        && first.find_node("scene").is_some()
        && (second.find_node("console").is_some() || second.find_node("project").is_some())
    {
        assign(first, ViewRegion::Editor, diagnostics);
        assign(second, ViewRegion::Panel, diagnostics);
    } else {
        assign(node, ViewRegion::Editor, diagnostics);
    }
}
fn assign(node: &mut DockNode, region: ViewRegion, diagnostics: &mut Vec<String>) {
    match node {
        DockNode::Panel { id, container, .. } => {
            if let Some(role) = container.role.as_deref() {
                if region != ViewRegion::Unassigned && role != region.role() {
                    diagnostics.push(format!("旧槽{id}与显式role {role}不同，保留原显式资格"));
                }
                return;
            }
            *container = metadata(region);
            if region == ViewRegion::Editor && id != "scene" {
                container.empty = crate::DockEmptyBehavior::Remove;
            }
            if region == ViewRegion::Unassigned {
                diagnostics.push(format!("旧容器{id}缺少可靠区域来源，原树保留为unassigned"));
            }
        }
        DockNode::Split { first, second, .. } => {
            assign(first, region, diagnostics);
            assign(second, region, diagnostics);
        }
    }
}
