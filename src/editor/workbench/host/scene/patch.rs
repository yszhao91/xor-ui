//! 场景增量在工作台状态上的原子应用。

use std::collections::{HashMap, HashSet};

use xor_ui::{EditorInspector, InspectorDocument, InspectorSession};

use crate::editor::workbench::{EditorEntity, state::EditorWorkbenchState};

use super::{
    EditorHierarchyPatch, EditorInspectorDocumentsPatch, EditorSceneModel, EditorSelectionPatch,
};

mod documents;
mod expansion;
pub(super) use documents::{prepare_documents, valid_patch_documents};
use expansion::{known_ids, normalize_expansion};

pub(super) fn replace(state: &mut EditorWorkbenchState, model: EditorSceneModel) -> bool {
    // 完整空模型表示宿主没有活动文档；不能保留上个文档的对象/属性/选区。
    if model.entities.is_empty()
        && model.inspector_documents.is_empty()
        && model.selected_entity_ids.is_empty()
    {
        state.clear_tool_inspector();
        state.clear_inspector_input();
        state.entities.clear();
        state.entity_inspectors.clear();
        state.selected_entity_ids.clear();
        state.selected_entity_id.clear();
        state.expanded_entity_ids.clear();
        state.hierarchy_scroll_row = 0;
        state.inspector_update_pending = false;
        state.inspector_operation = None;
        return true;
    }
    let Some(prepared) = prepare_documents(model.inspector_documents) else {
        return false;
    };
    let Some(entity_ids) = valid_entity_ids(&model.entities) else {
        return false;
    };
    if (entity_ids.is_empty() && !prepared.entities.is_empty())
        || prepared
            .entities
            .keys()
            .any(|id| !entity_ids.contains(id) && !model.selected_entity_ids.contains(id))
        || model
            .selected_entity_ids
            .iter()
            .any(|id| !entity_ids.contains(id) && !prepared.entities.contains_key(id))
    {
        return false;
    }
    let hierarchy_changed = state
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect::<HashSet<_>>()
        != entity_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
    let documents = prepared.entities;
    let mut inspectors = HashMap::new();
    for entity in &model.entities {
        let document = documents
            .get(&entity.id)
            .cloned()
            .unwrap_or_else(|| empty_document(&entity.id));
        inspectors.insert(
            entity.id.clone(),
            EditorInspector::new(InspectorSession::new(document)),
        );
    }
    let previous_ids = known_ids(state);
    state.entities = model.entities;
    state.entity_inspectors = inspectors;
    if hierarchy_changed {
        state.hierarchy_scroll_row = 0;
    }
    normalize_expansion(state, &previous_ids);
    let mut inspector_documents = documents.into_values().collect::<Vec<_>>();
    inspector_documents.extend(prepared.tool);
    apply_selection(
        state,
        EditorSelectionPatch {
            primary_entity_id: model.selected_entity_ids.last().cloned(),
            selected_entity_ids: model.selected_entity_ids,
            inspector_documents,
        },
    );
    true
}

pub(super) fn apply_hierarchy(
    state: &mut EditorWorkbenchState,
    patch: EditorHierarchyPatch,
) -> bool {
    match patch {
        EditorHierarchyPatch::Replace(entities) => replace_hierarchy(state, entities),
        EditorHierarchyPatch::Delta {
            added,
            updated,
            removed_entity_ids,
        } => apply_hierarchy_delta(state, added, updated, removed_entity_ids),
    }
}

fn replace_hierarchy(state: &mut EditorWorkbenchState, entities: Vec<EditorEntity>) -> bool {
    let Some(ids) = valid_entity_ids(&entities) else {
        return false;
    };
    let previous_ids = known_ids(state);
    state.entities = entities;
    state
        .entity_inspectors
        .retain(|entity_id, _| ids.contains(entity_id));
    for entity_id in ids {
        state
            .entity_inspectors
            .entry(entity_id.clone())
            .or_insert_with(|| {
                EditorInspector::new(InspectorSession::new(empty_document(&entity_id)))
            });
    }
    normalize_expansion(state, &previous_ids);
    let selected = state.selected_entity_ids.clone();
    let primary = state.selected_entity_id.clone();
    state.select_entities(selected, &primary);
    if state.entities.is_empty() {
        state.clear_tool_inspector();
        state.clear_inspector_input();
    }
    true
}

fn apply_hierarchy_delta(
    state: &mut EditorWorkbenchState,
    added: Vec<EditorEntity>,
    updated: Vec<EditorEntity>,
    removed: Vec<String>,
) -> bool {
    let removed = removed.into_iter().collect::<HashSet<_>>();
    let mut entities = state
        .entities
        .iter()
        .filter(|entity| !removed.contains(&entity.id))
        .cloned()
        .collect::<Vec<_>>();
    for update in updated {
        let Some(target) = entities.iter_mut().find(|entity| entity.id == update.id) else {
            return false;
        };
        *target = update;
    }
    for entity in added {
        if entities.iter().any(|current| current.id == entity.id) {
            return false;
        }
        entities.push(entity);
    }
    let Some(ids) = valid_entity_ids(&entities) else {
        return false;
    };
    let previous_ids = known_ids(state);
    state.entities = entities;
    // 空层级同时退休不属于层级节点的瞬态子对象Inspector，不能留下旧拾取目标。
    if state.entities.is_empty() {
        state.entity_inspectors.clear();
    }
    for entity_id in &removed {
        state.entity_inspectors.remove(entity_id);
    }
    for entity_id in ids {
        state
            .entity_inspectors
            .entry(entity_id.clone())
            .or_insert_with(|| {
                EditorInspector::new(InspectorSession::new(empty_document(&entity_id)))
            });
    }
    normalize_expansion(state, &previous_ids);
    let selected = state.selected_entity_ids.clone();
    let primary = state.selected_entity_id.clone();
    state.select_entities(selected, &primary);
    if state.entities.is_empty() {
        state.clear_tool_inspector();
        state.clear_inspector_input();
    }
    true
}

pub(super) fn apply_documents(
    state: &mut EditorWorkbenchState,
    patch: EditorInspectorDocumentsPatch,
) -> bool {
    let Some(prepared) = prepare_documents(patch.upsert) else {
        return false;
    };
    for entity_id in patch.removed_entity_ids {
        if state.entities.iter().any(|entity| entity.id == entity_id) {
            state.entity_inspectors.insert(
                entity_id.clone(),
                EditorInspector::new(InspectorSession::new(empty_document(&entity_id))),
            );
        }
    }
    for (entity_id, document) in prepared.entities {
        if !state.entities.iter().any(|entity| entity.id == entity_id) {
            continue;
        }
        match state.entity_inspectors.get_mut(&entity_id) {
            Some(inspector) => {
                inspector.synchronize_documents(vec![document]);
            }
            None => {
                state.entity_inspectors.insert(
                    entity_id,
                    EditorInspector::new(InspectorSession::new(document)),
                );
            }
        }
    }
    if let Some(tool) = prepared.tool {
        state.mount_tool_inspector(Some(tool));
    }
    true
}

pub(super) fn apply_selection(
    state: &mut EditorWorkbenchState,
    patch: EditorSelectionPatch,
) -> bool {
    let Some(prepared) = prepare_documents(patch.inspector_documents) else {
        return false;
    };
    let known = state
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect::<HashSet<_>>();
    let documents = prepared.entities;
    let selected = patch
        .selected_entity_ids
        .into_iter()
        .filter(|entity_id| known.contains(entity_id.as_str()) || documents.contains_key(entity_id))
        .collect::<Vec<_>>();
    // 非层级选择只在当前补丁携带专属 Inspector 时存在，离开选区后立即回收。
    state
        .entity_inspectors
        .retain(|entity_id, _| known.contains(entity_id.as_str()) || selected.contains(entity_id));
    for entity_id in &selected {
        let Some(document) = documents.get(entity_id).cloned() else {
            continue;
        };
        match state.entity_inspectors.get_mut(entity_id) {
            Some(inspector) => {
                inspector.synchronize_documents(vec![document]);
            }
            None => {
                state.entity_inspectors.insert(
                    entity_id.clone(),
                    EditorInspector::new(InspectorSession::new(document)),
                );
            }
        }
    }
    let primary = patch
        .primary_entity_id
        .filter(|entity_id| selected.contains(entity_id))
        .or_else(|| selected.last().cloned())
        .unwrap_or_default();
    state.select_entities(selected, &primary);
    state.inspector_update_pending = false;
    state.inspector_operation = None;
    state.mount_tool_inspector(prepared.tool);
    true
}

fn valid_entity_ids(entities: &[EditorEntity]) -> Option<HashSet<String>> {
    if entities.iter().any(|entity| entity.id.trim().is_empty()) {
        return None;
    }
    let ids = entities
        .iter()
        .map(|entity| entity.id.clone())
        .collect::<HashSet<_>>();
    (ids.len() == entities.len()).then_some(ids)
}

fn empty_document(entity_id: &str) -> InspectorDocument {
    InspectorDocument::new(vec![entity_id.to_string()], Vec::new())
}
