//! 原树结构/元数据验证；跨窗口Tab唯一性在一次纯调用中校验。
use super::*;
use crate::core::DockEmptyBehavior;
use std::collections::HashSet;

impl EditorWorkbench {
    pub fn validate_dock_layouts<'a>(
        roots: impl IntoIterator<Item = &'a DockNode>,
    ) -> Result<(), String> {
        let mut tabs = HashSet::new();
        for root in roots {
            validate_node(root, 0, true, &mut HashSet::new(), &mut tabs)?;
            validate_sidebar_slots(root, &mut HashSet::new())?;
        }
        Ok(())
    }
}
fn validate_sidebar_slots(node: &DockNode, roles: &mut HashSet<String>) -> Result<(), String> {
    match node {
        DockNode::Panel { container, .. } => {
            if let Some(role) = container.role.as_deref()
                && matches!(
                    role,
                    "xor.workbench.primary-sidebar" | "xor.workbench.secondary-sidebar"
                )
                && !roles.insert(role.into())
            {
                return Err(format!("同一工作台Sidebar不能有并排容器：{role}"));
            }
        }
        DockNode::Split {
            first,
            second,
            direction,
            id,
            ..
        } => {
            validate_sidebar_slots(first, roles)?;
            // 项目壳的上下两格共同占用一个主侧栏。不能依赖当前标签名，标签可移动。
            // 节点和标签唯一性已由 validate_node 对整棵树逐一检查。
            if id == "project-sidebar"
                && *direction == crate::core::SplitDirection::Vertical
                && let (
                    DockNode::Panel { container: top, .. },
                    DockNode::Panel {
                        id: bottom_id,
                        container: bottom,
                        ..
                    },
                ) = (first.as_ref(), second.as_ref())
                && bottom_id == "project-object-tree"
                && top.role.as_deref() == Some("xor.workbench.primary-sidebar")
                && top.role == bottom.role
            {
                return Ok(());
            }
            validate_sidebar_slots(second, roles)?;
        }
    }
    Ok(())
}
pub(super) fn validate_structure(root: &DockNode, explicit: bool) -> Result<(), String> {
    validate_node(root, 0, explicit, &mut HashSet::new(), &mut HashSet::new())
}
fn validate_node(
    node: &DockNode,
    depth: usize,
    explicit: bool,
    nodes: &mut HashSet<String>,
    tabs_seen: &mut HashSet<String>,
) -> Result<(), String> {
    if depth > 64 {
        return Err("Dock布局嵌套层级超过安全上限".into());
    }
    let id = node.get_id();
    if id.trim().is_empty() || !nodes.insert(id.into()) {
        return Err(format!("Dock节点标识无效或重复：{id}"));
    }
    match node {
        DockNode::Panel {
            tabs,
            active_tab,
            container,
            ..
        } => {
            container.validate().map_err(str::to_owned)?;
            if explicit && container.role.is_none() {
                return Err(format!("Dock容器缺少明确role：{id}"));
            }
            let valid_index = if tabs.is_empty() {
                *active_tab == 0 && container.empty != DockEmptyBehavior::Remove
            } else {
                *active_tab < tabs.len()
            };
            if !valid_index {
                return Err(format!("Dock面板{id}为空或活动标签越界"));
            }
            for tab in tabs {
                if tab.key.trim().is_empty() || !tabs_seen.insert(tab.key.clone()) {
                    return Err(format!("Dock标签标识无效或跨窗口重复：{}", tab.key));
                }
            }
        }
        DockNode::Split {
            ratio,
            first,
            second,
            ..
        } => {
            if !ratio.is_finite() || !(0.05..=0.95).contains(ratio) {
                return Err(format!("Dock分割比例超出安全范围：{ratio}"));
            }
            validate_node(first, depth + 1, explicit, nodes, tabs_seen)?;
            validate_node(second, depth + 1, explicit, nodes, tabs_seen)?;
        }
    }
    Ok(())
}
