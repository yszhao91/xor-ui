//! 初装展开与用户展开状态分开；层级刷新只能清除失效 ID。
use super::*;

pub(super) fn known_ids(state: &EditorWorkbenchState) -> HashSet<String> {
    state
        .entities
        .iter()
        .map(|entity| entity.id.clone())
        .collect()
}

pub(super) fn normalize_expansion(state: &mut EditorWorkbenchState, previous: &HashSet<String>) {
    let ids = state
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect::<HashSet<_>>();
    state
        .expanded_entity_ids
        .retain(|id| ids.contains(id.as_str()));
    let parents = state
        .entities
        .iter()
        .filter_map(|entity| entity.parent_id.as_deref())
        .collect::<HashSet<_>>();
    for entity in &state.entities {
        if !previous.contains(&entity.id)
            && entity.hierarchy_visible
            && entity.hierarchy_expanded_by_default
            && (entity.parent_id.is_none() || parents.contains(entity.id.as_str()))
            && !state.expanded_entity_ids.contains(&entity.id)
        {
            state.expanded_entity_ids.push(entity.id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::workbench::EditorWorkbenchProfile;

    fn entities() -> Vec<EditorEntity> {
        vec![
            EditorEntity::new("root", "零件"),
            EditorEntity::new("sketch", "草图")
                .with_parent("root")
                .initially_collapsed(),
            EditorEntity::new("edge", "线段").with_parent("sketch"),
        ]
    }

    #[test]
    fn hierarchy_refresh_keeps_user_collapse_for_replace_and_delta() {
        let mut state = EditorWorkbenchState::new_for_profile(EditorWorkbenchProfile::default());
        assert!(replace_hierarchy(&mut state, entities()));
        assert!(state.expanded_entity_ids.iter().any(|id| id == "root"));
        assert!(!state.expanded_entity_ids.iter().any(|id| id == "sketch"));
        state.expanded_entity_ids.clear();
        let mut changed = entities();
        changed[0].label = "已更新零件".into();
        assert!(replace_hierarchy(&mut state, changed));
        assert!(state.expanded_entity_ids.is_empty());
        assert!(apply_hierarchy_delta(
            &mut state,
            vec![EditorEntity::new("new", "新建").with_parent("root")],
            vec![],
            vec![]
        ));
        assert!(state.expanded_entity_ids.is_empty());
        state.expanded_entity_ids.push("sketch".into());
        assert!(replace_hierarchy(&mut state, entities()));
        assert_eq!(state.expanded_entity_ids, ["sketch"]);
    }
}
