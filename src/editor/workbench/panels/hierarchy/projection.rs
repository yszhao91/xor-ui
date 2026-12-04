//! EditorEntity 到通用 TreeNode 的结构投影。

use std::collections::{HashMap, HashSet};

use xor_ui::TreeNode;

use super::EditorEntity;

pub(super) fn build_nodes(entities: &[EditorEntity]) -> Vec<TreeNode> {
    let known = entities
        .iter()
        .filter(|entity| entity.hierarchy_visible)
        .map(|entity| entity.id.as_str())
        .collect::<HashSet<_>>();
    let mut roots = Vec::new();
    let mut children = HashMap::<String, Vec<usize>>::new();
    for (index, entity) in entities
        .iter()
        .enumerate()
        .filter(|(_, entity)| entity.hierarchy_visible)
    {
        match entity.parent_id.as_deref() {
            Some(parent) if parent != entity.id && known.contains(parent) => {
                children.entry(parent.to_string()).or_default().push(index);
            }
            _ => roots.push(index),
        }
    }

    let mut emitted = HashSet::new();
    let mut nodes = roots
        .into_iter()
        .map(|index| {
            node(
                index,
                entities,
                &children,
                &mut HashSet::new(),
                &mut emitted,
            )
        })
        .collect::<Vec<_>>();
    for index in 0..entities.len() {
        if entities[index].hierarchy_visible && !emitted.contains(&index) {
            nodes.push(node(
                index,
                entities,
                &children,
                &mut HashSet::new(),
                &mut emitted,
            ));
        }
    }
    nodes
}

fn node(
    index: usize,
    entities: &[EditorEntity],
    children: &HashMap<String, Vec<usize>>,
    ancestors: &mut HashSet<usize>,
    emitted: &mut HashSet<usize>,
) -> TreeNode {
    let entity = &entities[index];
    ancestors.insert(index);
    emitted.insert(index);
    let mut child_nodes = Vec::new();
    if let Some(indices) = children.get(&entity.id) {
        for child in indices {
            if !ancestors.contains(child) && !emitted.contains(child) {
                child_nodes.push(node(*child, entities, children, ancestors, emitted));
            }
        }
    }
    ancestors.remove(&index);
    TreeNode::new(entity.id.clone(), title(entity))
        .with_icon(entity_icon(entity))
        .with_children(child_nodes)
}

fn entity_icon(entity: &EditorEntity) -> xor_ui::SemanticIcon {
    use xor_ui::SemanticIcon;
    if entity.is_folder {
        return SemanticIcon::Folder;
    }
    match entity.actor_class_id.as_str() {
        "camera" => SemanticIcon::Camera,
        "world.terrain" => SemanticIcon::Terrain,
        "render.environment" => SemanticIcon::Scene,
        class if class.starts_with("light.") => SemanticIcon::Light,
        class if class.starts_with("mesh.") => SemanticIcon::Mesh,
        _ => SemanticIcon::Hierarchy,
    }
}

fn title(entity: &EditorEntity) -> String {
    let mut states = Vec::new();
    if !entity.active {
        states.push(xor_ui::t("editor.hierarchy_inactive"));
    }
    if entity.hidden {
        states.push(xor_ui::t("editor.hierarchy_hidden"));
    }
    if entity.locked {
        states.push(xor_ui::t("editor.hierarchy_locked"));
    }
    let prefix = if states.is_empty() {
        String::new()
    } else {
        format!("[{}] ", states.join("·"))
    };
    let layer = if entity.layer == "Default" {
        String::new()
    } else {
        format!(" · {}", entity.layer)
    };
    format!("{prefix}{}{layer}", entity.label)
}
