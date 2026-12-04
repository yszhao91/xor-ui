//! history：复用原类型和状态，保留原执行顺序。
use super::*;

impl InspectorSession {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn has_continuous_edit(&self) -> bool {
        self.continuous_edit.is_some()
    }

    pub fn last_operation(&self) -> Option<&str> {
        self.last_operation.as_deref()
    }

    pub fn commit_continuous_edit(&mut self) -> bool {
        let Some(edit) = self.continuous_edit.take() else {
            return false;
        };
        let after = self.snapshot();
        if edit.before == after {
            return false;
        }
        self.push_history(HistoryEntry {
            label: "拖拽调整属性".to_string(),
            before: edit.before,
            after,
        });
        self.last_operation = Some("拖拽调整属性".to_string());
        true
    }

    pub fn cancel_continuous_edit(&mut self) -> bool {
        let Some(edit) = self.continuous_edit.take() else {
            return false;
        };
        let changed = self.snapshot() != edit.before;
        self.restore(edit.before);
        if changed {
            self.last_operation = Some("取消拖拽调整".to_string());
        }
        changed
    }

    pub fn undo(&mut self) -> bool {
        self.cancel_continuous_edit();
        let Some(entry) = self.undo.pop_back() else {
            return false;
        };
        self.restore(entry.before.clone());
        self.last_operation = Some(format!("撤销：{}", entry.label));
        self.redo.push_back(entry);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.cancel_continuous_edit();
        let Some(entry) = self.redo.pop_back() else {
            return false;
        };
        self.restore(entry.after.clone());
        self.last_operation = Some(format!("重做：{}", entry.label));
        self.undo.push_back(entry);
        true
    }

    pub(super) fn snapshot(&self) -> InspectorSnapshot {
        InspectorSnapshot {
            document: self.document.clone(),
            selection_documents: self.selection_documents.clone(),
        }
    }

    pub(super) fn restore(&mut self, snapshot: InspectorSnapshot) {
        self.document = snapshot.document;
        self.selection_documents = snapshot.selection_documents;
        self.continuous_edit = None;
    }

    pub(super) fn push_history(&mut self, entry: HistoryEntry) {
        self.undo.push_back(entry);
        while self.undo.len() > self.history_capacity {
            self.undo.pop_front();
        }
        self.redo.clear();
    }

    pub(super) fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.continuous_edit = None;
        self.last_operation = None;
    }
}
