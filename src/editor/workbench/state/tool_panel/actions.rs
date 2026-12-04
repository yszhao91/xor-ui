//! 原工具字段/表格作者动作；仅职责拆分，不改事件或作者语义。
use super::*;
impl EditorToolPanelSession {
    pub(in crate::editor::workbench) fn commit_input(
        &mut self,
        value_id: &EditorToolValueId,
    ) -> Option<EditorToolValueChangeRequest> {
        let text = self.inputs.get(value_id)?.value().to_string();
        let kind = self.field(value_id)?.kind.clone();
        let value = match kind {
            EditorToolFieldKind::Text(_) => Some(EditorToolValue::Text(text)),
            EditorToolFieldKind::Number(_) if text.trim().is_empty() => None,
            EditorToolFieldKind::Number(_) => match text.trim().parse::<f64>() {
                Ok(number) if number.is_finite() => Some(EditorToolValue::Number(number)),
                _ => {
                    self.invalid_numbers.insert(value_id.clone());
                    return None;
                }
            },
            _ => return None,
        };
        self.invalid_numbers.remove(value_id);
        let field = self.field_mut(value_id)?;
        if field.value == value {
            return None;
        }
        field.value = value.clone();
        Some(EditorToolValueChangeRequest {
            panel_id: self.model.panel_id.clone(),
            value_id: value_id.clone(),
            revision: self.model.revision,
            value,
        })
    }

    pub(in crate::editor::workbench) fn toggle_boolean(
        &mut self,
        value_id: &EditorToolValueId,
    ) -> Option<EditorToolValueChangeRequest> {
        let field = self.field_mut(value_id)?;
        if !field.enabled || !field.visible || !matches!(field.kind, EditorToolFieldKind::Boolean) {
            return None;
        }
        let value = match field.value {
            Some(EditorToolValue::Boolean(value)) => !value,
            _ => true,
        };
        field.value = Some(EditorToolValue::Boolean(value));
        Some(EditorToolValueChangeRequest {
            panel_id: self.model.panel_id.clone(),
            value_id: value_id.clone(),
            revision: self.model.revision,
            value: Some(EditorToolValue::Boolean(value)),
        })
    }

    pub(in crate::editor::workbench) fn cycle_enumeration(
        &mut self,
        value_id: &EditorToolValueId,
    ) -> Option<EditorToolValueChangeRequest> {
        let field = self.field_mut(value_id)?;
        let EditorToolFieldKind::Enumeration(config) = &field.kind else {
            return None;
        };
        if !field.enabled || !field.visible {
            return None;
        }
        let enabled = config
            .options
            .iter()
            .filter(|option| option.enabled)
            .collect::<Vec<_>>();
        let current = match &field.value {
            Some(EditorToolValue::Enumeration(value)) => Some(value.as_str()),
            _ => None,
        };
        let index = current
            .and_then(|value| enabled.iter().position(|option| option.value == value))
            .map_or(0, |index| (index + 1) % enabled.len().max(1));
        let value = enabled.get(index)?.value.clone();
        field.value = Some(EditorToolValue::Enumeration(value.clone()));
        Some(EditorToolValueChangeRequest {
            panel_id: self.model.panel_id.clone(),
            value_id: value_id.clone(),
            revision: self.model.revision,
            value: Some(EditorToolValue::Enumeration(value)),
        })
    }

    pub(in crate::editor::workbench) fn select_table_row(
        &mut self,
        table_id: &EditorToolTableId,
        row_id: &EditorToolRowId,
    ) -> Option<EditorToolTableSelectionRequest> {
        let panel_id = self.model.panel_id.clone();
        let revision = self.model.revision;
        let table = self.table_mut(table_id)?;
        if !table
            .rows
            .iter()
            .any(|row| row.id == *row_id && row.enabled)
        {
            return None;
        }
        match table.selection.mode {
            EditorToolTableSelectionMode::None => return None,
            EditorToolTableSelectionMode::Single => {
                table.selection.selected_rows = vec![row_id.clone()];
            }
            EditorToolTableSelectionMode::Multiple => {
                if let Some(index) = table
                    .selection
                    .selected_rows
                    .iter()
                    .position(|selected| selected == row_id)
                {
                    table.selection.selected_rows.remove(index);
                } else {
                    table.selection.selected_rows.push(row_id.clone());
                }
            }
        }
        Some(EditorToolTableSelectionRequest {
            panel_id,
            table_id: table_id.clone(),
            revision,
            selected_rows: table.selection.selected_rows.clone(),
        })
    }
}
