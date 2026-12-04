use std::sync::Arc;

use xor_ui::Tree;
use xor_ui::data_display::TreeConfig;

use super::EditorEntity;
use super::cache::{HierarchyCache, HierarchyInput};

fn large_hierarchy() -> Vec<EditorEntity> {
    let mut entities = Vec::with_capacity(10_000);
    for root in 0..100 {
        let root_id = format!("root_{root}");
        entities.push(EditorEntity::new(&root_id, format!("Root {root}")));
        for child in 0..99 {
            entities.push(
                EditorEntity::new(
                    format!("{root_id}_child_{child}"),
                    format!("Child {root}:{child}"),
                )
                .with_parent(&root_id),
            );
        }
    }
    entities
}

#[test]
fn hierarchy_cache_keeps_stable_structure_and_materializes_only_viewport() {
    let entities = large_hierarchy();
    let mut cache = HierarchyCache::default();
    let first = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 7,
        expanded_ids: &[],
        selection_revision: 3,
        query: "",
        selected_ids: &[],
    });
    let tree = Tree::virtualized(
        TreeConfig::new(),
        Arc::clone(&first.model),
        Arc::clone(&first.view),
        Arc::clone(&first.expanded),
    )
    .size(260.0, 280.0)
    .scroll_row(50);

    assert_eq!(first.model.len(), 10_000);
    assert_eq!(tree.visible_row_count(), 100);
    assert!(tree.materialized_row_count() <= 200);
    assert_eq!(cache.rebuild_count(), 1);

    let stable = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 7,
        expanded_ids: &[],
        selection_revision: 3,
        query: "",
        selected_ids: &[],
    });
    assert_eq!(cache.rebuild_count(), 1);
    assert!(Arc::ptr_eq(&first.model, &stable.model));
    assert!(Arc::ptr_eq(&first.view, &stable.view));
}

#[test]
fn expansion_rebuilds_only_view_and_data_revision_rebuilds_model() {
    let mut entities = large_hierarchy();
    let mut cache = HierarchyCache::default();
    let first = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 1,
        expanded_ids: &[],
        selection_revision: 0,
        query: "",
        selected_ids: &[],
    });
    let expanded = vec!["root_0".to_string()];
    let second = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 1,
        expanded_ids: &expanded,
        selection_revision: 0,
        query: "",
        selected_ids: &[],
    });
    assert!(Arc::ptr_eq(&first.model, &second.model));
    assert!(!Arc::ptr_eq(&first.view, &second.view));
    assert_eq!(second.view.len(), 199);
    assert_eq!(cache.rebuild_count(), 1);

    entities[0].label = "Changed".to_string();
    let third = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 2,
        expanded_ids: &expanded,
        selection_revision: 0,
        query: "",
        selected_ids: &[],
    });
    assert!(!Arc::ptr_eq(&second.model, &third.model));
    assert_eq!(cache.rebuild_count(), 2);
}

#[test]
fn hidden_hierarchy_entity_remains_in_selection_snapshot() {
    let entities = vec![
        EditorEntity::new("visible", "Visible"),
        EditorEntity::new("hidden", "Hidden").hidden_from_hierarchy(),
    ];
    let selected = vec!["hidden".to_string()];
    let mut cache = HierarchyCache::default();
    let snapshot = cache.update(HierarchyInput {
        entities: &entities,
        hierarchy_revision: 1,
        expanded_ids: &[],
        selection_revision: 1,
        query: "",
        selected_ids: &selected,
    });
    let tree = Tree::virtualized(
        TreeConfig::new(),
        snapshot.model,
        snapshot.view,
        snapshot.expanded,
    )
    .shared_selected_keys(snapshot.selected, snapshot.selected_order);

    assert_eq!(tree.visible_row_count(), 1);
    assert!(tree.is_selected("hidden"));
}

#[test]
fn search_rebuilds_once_and_restores_original_expansion() {
    let entities = large_hierarchy();
    let expanded = vec!["root_1".to_string()];
    let selected = vec!["root_1".to_string()];
    let mut cache = HierarchyCache::default();
    let mut update = |query| {
        cache.update(HierarchyInput {
            entities: &entities,
            hierarchy_revision: 1,
            expanded_ids: &expanded,
            selection_revision: 1,
            query,
            selected_ids: &selected,
        })
    };
    let found = update("root_0_child_98");
    assert_eq!(found.view.len(), 2);
    assert!(found.expanded.contains("root_0"));
    assert!(found.selected.contains("root_1"));
    let stable = update("root_0_child_98");
    assert!(Arc::ptr_eq(&found.model, &stable.model));
    let restored = update("");
    assert_eq!(restored.view.len(), 199);
    assert!(!restored.expanded.contains("root_0"));
    assert!(restored.expanded.contains("root_1"));
}
