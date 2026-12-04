//! 原所有者的table职责；复用同一模型和执行合同。
use super::*;

pub(super) fn validate_table<'a>(
    table: &'a EditorToolTable,
    ids: &mut HashSet<&'a str>,
) -> Result<(), EditorToolPanelContractError> {
    valid_id(&table.id, "tables[].id")?;
    unique(ids, table.id.as_str(), "tables[].id")?;
    let mut column_ids = HashSet::new();
    for column in &table.columns {
        valid_id(&column.id, "tables[].columns[].id")?;
        unique(&mut column_ids, column.id.as_str(), "tables[].columns[].id")?;
        non_empty(&column.label, "tables[].columns[].label")?;
        if !column.width_weight.is_finite() || column.width_weight <= 0.0 {
            return Err(EditorToolPanelContractError::new(
                column.id.to_string(),
                "表格列宽权重必须是有限正数",
            ));
        }
    }
    let mut row_ids = HashSet::new();
    for row in &table.rows {
        valid_id(&row.id, "tables[].rows[].id")?;
        unique(&mut row_ids, row.id.as_str(), "tables[].rows[].id")?;
        if row
            .cells
            .keys()
            .any(|column| !column_ids.contains(column.as_str()))
        {
            return Err(EditorToolPanelContractError::new(
                row.id.to_string(),
                "表格行包含未声明的列",
            ));
        }
    }
    let selected = &table.selection.selected_rows;
    if matches!(table.selection.mode, EditorToolTableSelectionMode::None) && !selected.is_empty()
        || matches!(table.selection.mode, EditorToolTableSelectionMode::Single)
            && selected.len() > 1
    {
        return Err(EditorToolPanelContractError::new(
            table.id.to_string(),
            "表格选择数量与选择模式不一致",
        ));
    }
    let mut selected_ids = HashSet::new();
    if selected
        .iter()
        .any(|row| !row_ids.contains(row.as_str()) || !selected_ids.insert(row.as_str()))
    {
        return Err(EditorToolPanelContractError::new(
            table.id.to_string(),
            "表格选择包含未知或重复行",
        ));
    }
    Ok(())
}
