//! 原选择属性投影与显式工具文档准入；完整校验成功后才修改工作台。
use super::super::EditorScenePatch;
use super::*;
pub(in crate::editor::workbench::host::scene) struct PreparedInspectorDocuments {
    pub(in crate::editor::workbench::host::scene) entities: HashMap<String, InspectorDocument>,
    pub(in crate::editor::workbench::host::scene) tool: Option<InspectorDocument>,
}
pub(in crate::editor::workbench::host::scene) fn prepare_documents(
    documents: Vec<InspectorDocument>,
) -> Option<PreparedInspectorDocuments> {
    if !valid_documents(&documents) {
        return None;
    }
    let mut tool = None;
    let mut selection = Vec::new();
    for document in documents {
        if document.scope.is_selection() {
            selection.push(document);
        } else {
            tool = Some(document);
        }
    }
    Some(PreparedInspectorDocuments {
        entities: map_documents(selection),
        tool,
    })
}
fn valid_documents(documents: &[InspectorDocument]) -> bool {
    documents.iter().all(|d| {
        d.validate().is_ok()
            && !(d.scope.is_selection()
                && d.selected_entity_ids.is_empty()
                && !d.components.is_empty())
    }) && documents.iter().filter(|d| !d.scope.is_selection()).count() <= 1
}
fn tool_document(documents: &[InspectorDocument]) -> Option<&InspectorDocument> {
    documents.iter().find(|d| !d.scope.is_selection())
}
/// 两个分域可重复携带同一权威Tool；不接受冲突scope或“最后一个覆盖”。
pub(in crate::editor::workbench::host::scene) fn valid_patch_documents(
    patch: &EditorScenePatch,
) -> bool {
    let upserts = patch
        .inspector_documents
        .as_ref()
        .map(|p| p.upsert.as_slice())
        .unwrap_or(&[]);
    let selection = patch
        .selection
        .as_ref()
        .map(|p| p.inspector_documents.as_slice())
        .unwrap_or(&[]);
    if !valid_documents(upserts) || !valid_documents(selection) {
        return false;
    }
    match (tool_document(upserts), patch.selection.as_ref()) {
        (Some(document), Some(_)) => tool_document(selection) == Some(document),
        _ => true,
    }
}
fn map_documents(documents: Vec<InspectorDocument>) -> HashMap<String, InspectorDocument> {
    let mut entity_documents = HashMap::new();
    let mut overlays = Vec::new();
    for document in documents {
        if document.selected_entity_ids.len() > 1 {
            overlays.push(document);
        } else if let Some(entity_id) = document.selected_entity_ids.first().cloned() {
            entity_documents.insert(entity_id, document);
        }
    }
    for overlay in overlays {
        for entity_id in &overlay.selected_entity_ids {
            let target = entity_documents
                .entry(entity_id.clone())
                .or_insert_with(|| empty_document(entity_id));
            for component in &overlay.components {
                match target
                    .components
                    .iter_mut()
                    .find(|existing| existing.id == component.id)
                {
                    Some(existing) => *existing = component.clone(),
                    None => target.components.push(component.clone()),
                }
            }
        }
    }
    entity_documents
}
