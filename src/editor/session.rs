use super::{InspectorComponent, InspectorDocument, InspectorEditError, InspectorValue};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq)]
struct InspectorSnapshot {
    document: InspectorDocument,
    selection_documents: Vec<InspectorDocument>,
}

#[derive(Debug, Clone)]
struct HistoryEntry {
    label: String,
    before: InspectorSnapshot,
    after: InspectorSnapshot,
}

#[derive(Debug, Clone)]
struct ContinuousEdit {
    component_id: String,
    property_id: String,
    before: InspectorSnapshot,
}

/// Inspector 会话统一维护单选/多选编辑状态与撤销重做历史。
///
/// A session owns the merged document shown by the UI and the individual
/// selected documents that receive edits. This keeps mixed-value presentation,
/// batch writeback, and history in one transaction path.
#[derive(Debug, Clone)]
pub struct InspectorSession {
    document: InspectorDocument,
    selection_documents: Vec<InspectorDocument>,
    undo: VecDeque<HistoryEntry>,
    redo: VecDeque<HistoryEntry>,
    history_capacity: usize,
    continuous_edit: Option<ContinuousEdit>,
    last_operation: Option<String>,
}

impl InspectorSession {
    pub fn new(document: InspectorDocument) -> Self {
        Self {
            selection_documents: vec![document.clone()],
            document,
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            history_capacity: 128,
            continuous_edit: None,
            last_operation: None,
        }
    }

    /// Builds a session whose visible document is the intersection of all
    /// selected documents. A committed edit is written to every target.
    pub fn from_selection(documents: Vec<InspectorDocument>) -> Option<Self> {
        let document = InspectorDocument::merge_selection(&documents)?;
        Some(Self {
            document,
            selection_documents: documents,
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            history_capacity: 128,
            continuous_edit: None,
            last_operation: None,
        })
    }

    pub fn with_history_capacity(mut self, history_capacity: usize) -> Self {
        self.history_capacity = history_capacity.max(1);
        self
    }

    pub fn document(&self) -> &InspectorDocument {
        &self.document
    }

    /// Individual selected documents after batch writeback.
    pub fn selection_documents(&self) -> &[InspectorDocument] {
        &self.selection_documents
    }

    pub fn selection_count(&self) -> usize {
        self.selection_documents.len()
    }

    pub fn replace_document(&mut self, document: InspectorDocument) {
        self.document = document.clone();
        self.selection_documents = vec![document];
        self.clear_history();
    }

    pub fn replace_selection(&mut self, documents: Vec<InspectorDocument>) -> bool {
        let Some(document) = InspectorDocument::merge_selection(&documents) else {
            return false;
        };
        self.document = document;
        self.selection_documents = documents;
        self.clear_history();
        true
    }

    /// 用宿主权威数据刷新当前文档，同时保留 Inspector 本地编辑历史。
    pub fn synchronize_selection(&mut self, documents: Vec<InspectorDocument>) -> bool {
        let Some(document) = InspectorDocument::merge_selection(&documents) else {
            return false;
        };
        // 宿主可能按帧发布权威场景快照。相同快照必须保持幂等，否则上层会
        // 重建 PropertyGrid，正在进行的文本编辑、光标与选择状态都会丢失。
        if self.document == document && self.selection_documents == documents {
            return false;
        }
        self.document = document;
        self.selection_documents = documents;
        self.continuous_edit = None;
        self.last_operation = None;
        true
    }

    pub fn set_value(
        &mut self,
        component_id: &str,
        property_id: &str,
        value: InspectorValue,
    ) -> bool {
        self.apply_to_selection("设置属性", |document| {
            document.set_value(component_id, property_id, value.clone())
        })
    }

    /// Applies a live value without adding one history entry per pointer move.
    ///
    /// The first preview captures the complete selection snapshot. Call
    /// [`Self::commit_continuous_edit`] on pointer release or
    /// [`Self::cancel_continuous_edit`] on Escape.
    pub fn preview_value(
        &mut self,
        component_id: &str,
        property_id: &str,
        value: InspectorValue,
    ) -> bool {
        let same_edit = self.continuous_edit.as_ref().is_some_and(|edit| {
            edit.component_id == component_id && edit.property_id == property_id
        });
        if self.continuous_edit.is_some() && !same_edit {
            self.commit_continuous_edit();
        }
        if self.continuous_edit.is_none() {
            self.continuous_edit = Some(ContinuousEdit {
                component_id: component_id.to_string(),
                property_id: property_id.to_string(),
                before: self.snapshot(),
            });
        }
        let changed = Self::apply_operation(
            &mut self.selection_documents,
            component_id,
            property_id,
            value,
        );
        if changed {
            self.rebuild_merged_document();
            self.last_operation = Some("预览属性".to_string());
        }
        changed
    }

    pub fn edit_text(
        &mut self,
        component_id: &str,
        property_id: &str,
        source: &str,
    ) -> Result<bool, InspectorEditError> {
        let Some(property) = self.document.property(component_id, property_id) else {
            return Ok(false);
        };
        if property.read_only {
            return Err(InspectorEditError::ReadOnly);
        }
        let template = if property.value.is_mixed() {
            property.default_value.as_ref().unwrap_or(&property.value)
        } else {
            &property.value
        };
        let value = property.editor.parse(source, template)?;
        Ok(self.set_value(component_id, property_id, value))
    }

    pub fn reset_property(&mut self, component_id: &str, property_id: &str) -> bool {
        self.apply_to_selection("重置属性", |document| {
            document.reset_property(component_id, property_id)
        })
    }

    pub fn add_component(&mut self, component: InspectorComponent) -> bool {
        self.apply_to_selection("添加组件", |document| {
            document.add_component(component.clone())
        })
    }

    pub fn remove_component(&mut self, component_id: &str) -> bool {
        self.apply_to_selection("删除组件", |document| {
            document.remove_component(component_id)
        })
    }

    pub fn move_component(&mut self, component_id: &str, offset: isize) -> bool {
        self.apply_to_selection("排序组件", |document| {
            document.move_component(component_id, offset)
        })
    }

    pub fn toggle_component(&mut self, component_id: &str) -> bool {
        self.apply_to_selection("折叠组件", |document| {
            document.toggle_component(component_id)
        })
    }

    pub fn set_component_expanded_without_history(
        &mut self,
        component_id: &str,
        expanded: bool,
    ) -> bool {
        let mut changed = self.document.set_component_expanded(component_id, expanded);
        for document in &mut self.selection_documents {
            changed |= document.set_component_expanded(component_id, expanded);
        }
        changed
    }

    fn apply_to_selection<F>(&mut self, label: &str, mut operation: F) -> bool
    where
        F: FnMut(&mut InspectorDocument) -> bool,
    {
        self.commit_continuous_edit();
        let before = self.snapshot();
        let mut changed = false;
        for document in &mut self.selection_documents {
            changed |= operation(document);
        }
        if !changed {
            return false;
        }
        self.rebuild_merged_document();
        let after = self.snapshot();
        self.push_history(HistoryEntry {
            label: label.to_string(),
            before,
            after,
        });
        self.last_operation = Some(label.to_string());
        true
    }

    fn apply_operation(
        documents: &mut [InspectorDocument],
        component_id: &str,
        property_id: &str,
        value: InspectorValue,
    ) -> bool {
        let mut changed = false;
        for document in documents {
            changed |= document.set_value(component_id, property_id, value.clone());
        }
        changed
    }

    fn rebuild_merged_document(&mut self) {
        let expanded = self
            .document
            .components
            .iter()
            .map(|component| (component.id.clone(), component.expanded))
            .collect::<Vec<_>>();
        if let Some(mut document) = InspectorDocument::merge_selection(&self.selection_documents) {
            for (component_id, is_expanded) in expanded {
                document.set_component_expanded(&component_id, is_expanded);
            }
            self.document = document;
        }
    }
}

#[cfg(test)]
mod tests;

#[path = "session/history.rs"]
mod history;
